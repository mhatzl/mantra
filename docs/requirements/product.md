# `product`: Group requirements per product

A product is the core part that bundles a group of requirements and their relation
between them and other artifacts.

## `product.multiple`: Handle multiple products in one mantra collection

*mantra* must be able to collect data for multiple products in one collection,
because several products may be defined in the same workspace.
e.g. embedded device and related host application

## `product.relations`: Allow relations between products

It must be possible to define requirement relations between products,
which allows to implicitly create a product hierarchy.

Products such as cars can be seen as consisting of several smaller products.
Being able to define relations between requirements of different products allows to model such complex products.
