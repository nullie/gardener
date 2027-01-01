{ config, lib, ... }:
let
  gardenerConfig = config.services.gardener;
  pluralToSingular = {
    files = "file";
    directories = "directory";
    symlinks = "symlink";
  };

  foo =
    gardenerConfig.availableModules.system.nixos.ephemeral
    |> lib.mapAttrsToList (
      type:
      map (
        path:
        let
        in
        {
          inherit path;
          type = pluralToSingular.${type} or type;
        }
      )
    )
    |> builtins.concatLists;
  bar =
    foo
    |> map (
      entry:
      let
        components = lib.path.subpath.components (lib.removePrefix "/" entry.path);
      in
      {
        qux = lib.setAttrByPath components { };
        inherit (entry) type;
      }
    );
  # bar =
  #   builtins.concatLists
  #   <| lib.mapAttrsToList (
  #     _userName: userConfig:
  #     let
  #     in
  #     [ ]
  # )
  #   <| gardenerConfig.users;
in
{
  options.services.gardener.tree = lib.mkOption { readOnly = true; };

  config.services.gardener.tree = bar;
}
