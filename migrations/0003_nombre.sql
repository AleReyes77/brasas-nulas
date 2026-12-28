-- El restaurante pasó a llamarse Brasas Nulas y La Nueve ya no explica su nombre.
UPDATE burgers
SET description = replace(description, 'Es la hamburguesa que explica el nombre del restaurante.', 'Si solo vas a probar una, que sea esta.')
WHERE slug = 'la-nueve';
