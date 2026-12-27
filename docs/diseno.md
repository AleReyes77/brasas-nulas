# Diseño

## La idea

Una buena hamburguesa se entiende de arriba abajo, y una página también se recorre de arriba abajo. El sitio es la hamburguesa: la portada la abre en nueve capas y cada capítulo es una de ellas, en el mismo orden en que se muerde. Al llegar al final las nueve caen una sobre otra y falta una sola cosa, que es reservar.

| Capa | Capítulo | Cómo se llega |
| --- | --- | --- |
| Pan | La casa y las horas del horno | Migas: la imagen se desmorona |
| Pepinillo | Experiencias, de lado | Rebanadas con el retraso de un cuchillo |
| Cebolla | Opiniones, en un aro que gira | Aros que se abren desde el centro |
| Tocino | Carta | Lonjas onduladas desde los dos lados |
| Queso | Temporada y cupones | Se derrite desde arriba |
| Carne | Las seis hamburguesas | Fuego filmado |
| Tomate | Galería curva | Burbujas de agua |
| Lechuga | Ubicación y mapa | Hojas, de lo más claro a lo más oscuro |
| Base | Reservas | Fuego filmado |

## Por qué WebGL y no Canvas 2D

Una transición a pantalla completa cambia dos millones de puntos por cuadro. Canvas 2D los calcula en el procesador; WebGL los reparte en la tarjeta gráfica, así que puede mezclar dos videos, un relieve y una llama sin perder fluidez. Además, el sombreador lee la llama de un video real: el borde que quema la imagen no es un dibujo, es fuego.

Hay un solo lienzo fijo detrás de la página. El texto es HTML normal, encima: se puede seleccionar, traducir, leer con un lector de pantalla e indexar.

## Profundidad con fotos

Cada foto recortada lleva un mapa de relieve. La malla se deforma con él y con la curva de un objeto redondo, y una luz sigue al cursor. Por eso una foto plana gira unos grados y se ve como una cosa. Para lo que tiene que girar entero se usan escaneos reales (los panes y la cebolla) y una vuelta filmada de 72 cuadros.

## El gesto

Las palabras grandes entran altas y estrechas y algo las aplasta hasta dejarlas anchas, como la carne contra el hierro. Lo hace la propia letra: Anybody es una tipografía variable que va de 50 a 150 de ancho. El mismo gesto está en los botones, en el total de la comanda y en el menú.

## Color

Cada color sale de un ingrediente.

| Nombre | Valor | Uso |
| --- | --- | --- |
| Costra | `#1A0F0A` | Fondo |
| Miga | `#F3E3C3` | Texto |
| Cheddar | `#F2A516` | Acción y capítulo del queso |
| Corteza | `#D8913A` | Líneas |
| Cebolla | `#7A1F4F` | Opiniones |
| Lechuga | `#4E7A1C` | Ubicación |
| Tomate | `#C8321A` | Avisos y galería |

El ritmo alterna oscuro y claro: la casa es harina, la temporada es queso a pleno color y el resto es brasa.

## Fluidez

- La resolución de la escena se ajusta sola: baja si los cuadros llegan tarde y sube cuando sobra tiempo.
- Solo corre el video del capítulo que se ve, y cada uno se pide al acercarse.
- Cada transición es un programa aparte, compilado durante la espera inicial.
- Los videos de la galería se copian a un lienzo pequeño 15 veces por segundo: compuestos en la pared inclinada la frenaban a la mitad.
- En una Intel UHD, recorriendo la página rápido, los capítulos van entre 50 y 60 cuadros por segundo.

## Para todas las personas

- Con «reducir movimiento» activado en el sistema no hay escena ni recorridos: todo aparece quieto, completo y en orden.
- Sin WebGL, cada capítulo muestra su propio video.
- Hay un botón para pausar el movimiento, el sonido empieza apagado y el cursor del sistema nunca se oculta.
- El carril de experiencias, el mostrador y la galería también se recorren con el teclado.
