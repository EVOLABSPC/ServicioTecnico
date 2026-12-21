//! Eventos del backend hacia la interfaz.
//!
//! Estado en la Fase 0: vacío a propósito. Los eventos de frames (canal ≤60 Hz),
//! conexión/desconexión y progreso de diagnóstico se definen en la Fase 2, cuando
//! exista el `FrameHub` de `evo-app`. Este módulo fija el lugar donde vivirán para
//! que la estructura del repositorio no cambie después.
