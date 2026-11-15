{
  description = "Example: a minimal ui_qml module that resolves a program ID through lez_registry";

  nixConfig = {
    extra-substituters = [ "https://cache.nix.logos.co/public" ];
    extra-trusted-public-keys = [ "public:l4HrXgL4nw246+LBh2SOJyhz64BoGegOYLheT/iIAPU=" ];
  };

  inputs = {
    # Same builder tag as modules/lez_registry_ui (MODULE_BUILDER_TAG in pins.conf).
    logos-module-builder.url = "github:logos-co/logos-module-builder/0.3.3";
    # Input name must equal the dependency name in metadata.json. In your own repo, point this at the
    # lez_registry flake you build or fetch; here it is the sibling directory of this checkout.
    lez_registry = {
      url = "path:../../modules/lez_registry";
      inputs.logos-module-builder.follows = "logos-module-builder";
    };
  };

  outputs = inputs@{ logos-module-builder, ... }:
    logos-module-builder.lib.mkLogosQmlModule {
      src = ./.;
      configFile = ./metadata.json;
      flakeInputs = inputs;
    };
}
