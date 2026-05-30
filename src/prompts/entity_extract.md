# Entity Extraction

Extract named entities from the seed text below.

## Instructions
- Identify all significant entities (people, organizations, locations, events, concepts, products).
- Return a JSON array of objects with fields:
  - `id`: stable kebab-case identifier
  - `kind`: one of `Person`, `Organization`, `Location`, `Event`, `Concept`, `Product`, `Other`
  - `label`: human-readable display name
  - `attrs`: optional key-value map of extra attributes

## Seed Text
{{seed_text}}

## Output Format
Return **only** a JSON array. No markdown fences, no commentary.
