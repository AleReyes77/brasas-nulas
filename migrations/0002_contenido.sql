-- Contenido inicial de la casa. Todo se puede cambiar después desde el panel.

INSERT INTO zones (id, slug, name, description, seats, position) VALUES
    (1, 'salon', 'Salón', 'Madera, lámparas bajas y mesas separadas.', 40, 1),
    (2, 'barra', 'Barra de la brasa', 'Diez puestos frente al fuego.', 10, 2),
    (3, 'terraza', 'Terraza', 'Al aire libre, bajo techo.', 26, 3);

INSERT INTO burgers (slug, name, tagline, description, layers, allergens, price_cents, daily_stock, image, position) VALUES
    ('la-nueve', 'La Nueve', 'La de la casa, con las nueve capas completas.',
     'Dos discos de res madurada, cheddar, salsa rosada ahumada y todo lo fresco que pide la carne. Es la hamburguesa que explica el nombre del restaurante.',
     'Pan brioche horneado hoy
Pepinillo de la casa
Cebolla blanca
Salsa rosada ahumada
Cheddar
Doble carne de res madurada
Tomate
Lechuga
Base tostada en mantequilla', 'Gluten, lácteos, huevo, mostaza', 1650, 60, 'la-nueve', 1),
    ('doble-costra', 'Doble Costra', 'Dos discos aplastados contra el hierro hasta crujir.',
     'Carne aplastada a 250 grados para que el borde se vuelva costra. Cheddar entre los dos discos, pepinillo y la salsa de la casa.',
     'Pan de papa
Pepinillo de la casa
Salsa de la casa
Cheddar
Carne aplastada
Cheddar
Carne aplastada
Base bañada en su jugo', 'Gluten, lácteos, huevo, mostaza', 1500, 80, 'doble-costra', 2),
    ('tocino-y-mermelada', 'Tocino y Mermelada', 'Ahumado, dulce y con pan de tres semillas.',
     'Tocino curado en casa y una mermelada de cebolla y tocino que se cocina toda la mañana. El pan lleva ajonjolí blanco, negro y linaza.',
     'Pan de tres semillas
Tocino ahumado
Mermelada de cebolla y tocino
Cheddar
Carne de res madurada
Pepinillo de la casa
Mayonesa de mostaza
Base tostada', 'Gluten, lácteos, huevo, mostaza, ajonjolí', 1750, 40, 'tocino-y-mermelada', 3),
    ('cheddar-viejo', 'Cheddar Viejo', 'Queso de doce meses, derretido sobre doble carne.',
     'El cheddar madurado un año se derrite más lento y sabe más hondo. Va sobre dos discos marcados a la brasa, con cebolla blanca y pepinillo.',
     'Pan brioche horneado hoy
Mayonesa de la casa
Pepinillo de la casa
Cheddar de doce meses
Doble carne de res madurada
Cebolla blanca
Salsa de tomate asado
Base tostada', 'Gluten, lácteos, huevo', 1800, 36, 'cheddar-viejo', 4),
    ('la-huerta', 'La Huerta', 'Sin carne y con la misma brasa.',
     'Disco de remolacha y frijol, bocados crujientes de garbanzo, cebolla encurtida y hojas de la huerta. Pasa por el mismo fuego que las demás.',
     'Pan con ajonjolí
Lechuga
Cebolla encurtida
Bocados crujientes de garbanzo
Pepinillo de la casa
Disco de remolacha y frijol
Mayonesa vegetal
Base tostada', 'Gluten, ajonjolí, mostaza', 1450, 30, 'la-huerta', 5),
    ('cebolla-lenta', 'Cebolla Lenta', 'Seis horas de cebolla sobre carne y queso.',
     'Cebolla cocinada seis horas a fuego bajo, queso blanco fundido y lechuga cortada fina. La más suave de la carta.',
     'Pan brioche horneado hoy
Mayonesa de la casa
Cebolla de seis horas
Queso blanco fundido
Carne de res madurada
Lechuga cortada fina
Base tostada', 'Gluten, lácteos, huevo', 1600, 36, 'cebolla-lenta', 6);

INSERT INTO dishes (section, name, description, price_cents, image, position) VALUES
    ('entradas', 'Tocino grueso con miel de jicote', 'Corte de dos dedos, ahumado en casa y glaseado en la brasa.', 900, 'plato-tocino', 1),
    ('entradas', 'Aros de cebolla morada', 'Rebozo ligero y sal de apio.', 700, 'plato-cebolla', 2),
    ('entradas', 'Pepinillos fritos', 'Nuestros pepinillos, con crema agria y eneldo.', 650, 'plato-pepinillo', 3),
    ('guarniciones', 'Papas de doble fritura', 'Cortadas a mano, crujientes por fuera y cremosas por dentro.', 600, 'plato-papas', 4),
    ('guarniciones', 'Tomate de Jinotega con albahaca', 'Tomate maduro, aceite de oliva y sal gruesa.', 750, 'plato-tomate', 5),
    ('guarniciones', 'Hojas de la huerta', 'Lechugas cortadas el mismo día y limón asado.', 650, 'plato-hojas', 6),
    ('postres', 'Tres leches ahumado', 'El de siempre, con la leche pasada por humo de madera.', 700, '', 7),
    ('postres', 'Cacao de Matagalpa', 'Crema de cacao al 70 %, sal y pan tostado.', 750, '', 8),
    ('bebidas', 'Ron viejo y naranja', 'Ron nicaragüense de doce años, amargo y cáscara de naranja quemada.', 1100, 'plato-trago', 9),
    ('bebidas', 'Ácido de cítricos', 'Ron blanco, limón, naranja agria y espuma.', 950, 'plato-coctel', 10),
    ('bebidas', 'Limonada de pepino', 'Sin alcohol. Pepino, limón y hierbabuena.', 500, '', 11);

INSERT INTO experiences (id, slug, name, summary, description, minutes, price_cents, min_party, max_party, weekdays, from_min, to_min, zone_id, image, position) VALUES
    (1, 'a-la-carta', 'Mesa a la carta', 'Reservas tu mesa y eliges al llegar.',
     'La forma más sencilla de venir. Si quieres asegurar una hamburguesa, puedes apartarla ahora: de cada una hacemos un número fijo al día.',
     90, 0, 1, 8, '1234567', 0, 1440, NULL, 'exp-carta', 1),
    (2, 'barra-de-la-brasa', 'Barra de la brasa', 'Cinco bocados, sentado frente al fuego.',
     'Diez puestos delante de la parrilla. El equipo cocina para ti cinco bocados seguidos y te cuenta qué pasa con cada uno.',
     105, 3800, 1, 4, '234567', 720, 1290, 2, 'exp-barra', 2),
    (3, 'nueve-tiempos', 'Nueve tiempos', 'Cada capa se sirve como un plato.',
     'Un menú largo que desarma la hamburguesa: del pan a la base, cada capa llega sola y termina en la hamburguesa completa. Incluye maridaje con o sin alcohol.',
     150, 7200, 2, 8, '456', 1110, 1260, 1, 'exp-nueve', 3),
    (4, 'taller-de-pan', 'Taller de pan y brasa', 'Amasas, horneas y te llevas seis panes.',
     'Dos horas en la mesa de trabajo. Aprendes la masa, formas tus panes, armas tu hamburguesa y te vas con media docena para la casa.',
     120, 4500, 1, 6, '67', 720, 780, 1, 'exp-taller', 4);

INSERT INTO seasons (name, note, starts_on, ends_on, weekdays, percent) VALUES
    ('Temporada de fiestas', 'Horno encendido más temprano y más panes por día.', '2026-12-15', '2027-01-06', '1234567', 10),
    ('Brasa lenta', 'De martes a jueves la casa va más tranquila y todo cuesta 10 % menos.', '2027-01-07', '2027-12-14', '234', -10);

INSERT INTO coupons (code, description, kind, value, min_total_cents, starts_on, ends_on, max_uses, public) VALUES
    ('CAPA9', '9 % menos en tu primera reserva con hamburguesas apartadas o experiencia.', 'porcentaje', 9, 0, '2026-12-01', '2027-06-30', 900, 1),
    ('PANCALIENTE', 'Cinco dólares menos a partir de cuarenta.', 'monto', 500, 4000, '2026-12-01', '2027-12-31', 0, 0);

INSERT INTO reviews (name, rating, body, sample, visible, created_at) VALUES
    ('Mesa del salón', 5, 'Pedí la Doble Costra y entendí por qué la anuncian por el borde: cruje de verdad y por dentro sigue jugosa.', 1, 1, 1796083200),
    ('Barra de la brasa', 5, 'Ver cómo voltean la carne a un metro de distancia cambia la cena. El tercer bocado, el de tocino, fue el mejor.', 1, 1, 1796169600),
    ('Terraza', 4, 'Fuimos con mi mamá, que no come carne. La Huerta le gustó tanto que pidió la receta del disco de remolacha.', 1, 1, 1796256000),
    ('Taller de pan', 5, 'Mis panes salieron torcidos y riquísimos. Me llevé seis y no llegaron a la mañana siguiente.', 1, 1, 1796342400);

INSERT INTO media (kind, file, poster, alt, width, height, position) VALUES
    ('foto', 'g-armar', '', 'Una mano sostiene una hamburguesa con queso y tocino junto a unas papas', 4, 6, 1),
    ('video', 'v-tocino', 'v-tocino', 'Tiras de tocino dorándose en la parrilla', 16, 9, 2),
    ('foto', 'g-salon', '', 'El salón al final de la tarde, con lámparas encendidas', 3, 2, 3),
    ('foto', 'g-llama', '', 'Llamarada sobre una sartén en la cocina', 9, 16, 4),
    ('foto', 'g-trufa', '', 'Hamburguesa con láminas de trufa, queso fundido y rúcula', 3, 4, 5),
    ('foto', 'g-panes', '', 'Panes con semillas recién salidos del horno', 2, 3, 6),
    ('video', 'v-costra', 'v-costra', 'Un disco de carne se dora en la plancha', 16, 9, 7),
    ('foto', 'g-manos', '', 'Una persona levanta una hamburguesa con las dos manos', 3, 2, 8),
    ('foto', 'g-barra', '', 'La barra con lámparas colgantes y luz naranja', 2, 3, 9),
    ('foto', 'g-fuego', '', 'Hamburguesa de pan brillante sobre una tabla de madera', 2, 3, 10),
    ('foto', 'g-cocina', '', 'Fuego alto en la cocina, visto desde el salón', 3, 4, 11),
    ('foto', 'g-mesa', '', 'Hamburguesas y copas en una mesa compartida', 4, 3, 12);
