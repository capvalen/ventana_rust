# Taste

## Workflow
- Prefiere correr él mismo las compilaciones/ejecuciones (cargo build, cargo run); cuando el agente compila o ejecuta el binario por su cuenta lo corrige pidiendo que no lo haga. Confidence: 0.7

## Communication
- Escribe y espera respuestas en español. Confidence: 0.8
- Prefiere que se le explique y enseñe el porqué de lo que se hace: pregunta por conceptos del código, pide que le enseñen los pasos ("quiero que me enseñes a compilarlo") y pide que los procedimientos queden documentados en un markdown del repo (BUILD.md), completo con secciones de optimización/reducción de tamaño. Confidence: 0.65

## Code style
- Prefiere usar assets de imagen ya listos (p. ej. PNG cargados directo con `from_png_bytes`) en vez de rasterizar SVG en runtime cuando el asset ya existe. Confidence: 0.55
