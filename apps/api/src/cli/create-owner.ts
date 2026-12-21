import { createInterface } from 'node:readline/promises';
import { stdin, stdout } from 'node:process';
import { SetupOwnerSchema } from '@taller-pro/shared';
import { createInitialOwner } from '../application/auth-service.js';
import { loadEnvironment } from '../infrastructure/config/env.js';
import { createDatabase } from '../infrastructure/database/prisma.js';

const readHidden = (prompt: string): Promise<string> => new Promise((resolve, reject) => {
  if (!stdin.isTTY || typeof stdin.setRawMode !== 'function') {
    reject(new Error('La contraseña requiere una terminal interactiva; no se lee desde argumentos ni se muestra en pantalla.'));
    return;
  }
  stdout.write(prompt);
  stdin.setRawMode(true);
  stdin.resume();
  stdin.setEncoding('utf8');
  let value = '';
  const finish = (error?: Error) => {
    stdin.off('data', onData);
    stdin.setRawMode(false);
    stdout.write('\n');
    if (error) reject(error);
    else resolve(value);
  };
  const onData = (chunk: string) => {
    for (const character of chunk) {
      if (character === '\u0003') return finish(new Error('Operación cancelada.'));
      if (character === '\r' || character === '\n') return finish();
      if (character === '\u007f' || character === '\b') value = value.slice(0, -1);
      else if (character >= ' ') value += character;
    }
  };
  stdin.on('data', onData);
});

const main = async () => {
  const prompt = createInterface({ input: stdin, output: stdout });
  const name = await prompt.question('Nombre del propietario: ');
  const email = await prompt.question('Correo electrónico: ');
  prompt.close();
  const password = await readHidden('Contraseña (mínimo 12 caracteres): ');
  const input = SetupOwnerSchema.parse({ name, email, password });
  const environment = loadEnvironment();
  const database = createDatabase(environment.DATABASE_URL, environment.NODE_ENV === 'development');
  try {
    const owner = await createInitialOwner(database, input, { requestId: 'owner-cli' });
    console.info(`Propietario creado: ${owner.email}`);
  } finally {
    await database.$disconnect();
  }
};

main().catch((error: unknown) => {
  console.error(error instanceof Error ? error.message : 'No se pudo crear el propietario.');
  process.exitCode = 1;
});
