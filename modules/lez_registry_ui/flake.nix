{
  description = "LEZ program registry: UI module (ui_qml, one call funnel to lez_registry)";

  nixConfig = {
    extra-substituters = [ "https://cache.nix.logos.co/public" ];
    extra-trusted-public-keys = [ "public:l4HrXgL4nw246+LBh2SOJyhz64BoGegOYLheT/iIAPU=" ];
  };

  inputs = {
    # MODULE_BUILDER_TAG in pins.conf.
    logos-module-builder.url = "github:logos-co/logos-module-builder/0.3.3";
    # Input name must equal the dependency name in metadata.json.
    lez_registry = {
      url = "path:../lez_registry";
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
