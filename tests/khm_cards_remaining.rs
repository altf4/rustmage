use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

#[test]
fn every_snow_covered_basic_enters_untapped_and_produces_its_subtypes_snow_mana() {
    let p = Player::P0;
    for (color, kind) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let definition = Card::from_name(&format!("Snow-Covered {kind}")).unwrap();
        assert!(definition.is_basic_land() && definition.is_snow());
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0; 6];
        let land = spawn(&mut game, p, definition, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let object = game.object_view(land);
        assert!(object.snow && object.has_subtype(kind) && !object.tapped);
        assert_eq!(object.zone, Zone::Battlefield);

        let action = Action::TapMana { card: land };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        let mut amount = [0; 6];
        amount[color] = 1;
        assert_eq!(game.state.players[p.index()].mana, amount);
        assert!(
            game.observe(p)
                .mana_lots
                .iter()
                .any(|lot| { lot.player == p && lot.snow_source && lot.amounts == amount })
        );
    }
}
