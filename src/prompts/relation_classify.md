# Relation Classification

Classify semantic relations between the provided entities based on the seed text.

## Instructions
- For each pair of entities that share a meaningful relationship, emit a relation.
- Return a JSON array of objects with fields:
  - `src`: source entity `id`
  - `dst`: target entity `id`
  - `kind`: one of `WorksFor`, `LocatedIn`, `PartOf`, `Influences`, `Causes`, `RelatedTo`, `Other`
  - `weight`: integer strength (1–10)
  - `attrs`: optional key-value map of extra attributes

## Seed Text
{{seed_text}}

## Entities
{{entities}}

## Output Format
Return **only** a JSON array. No markdown fences, no commentary.
