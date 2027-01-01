use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

#[test]
fn double_x_delve_needs_two_generic_per_unit_and_never_pays_black() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5258),
                amount: AmountValue::ChosenX,
                tapped: true,
            }],
        ),
        extras: &CardExtras {
            has_delve: true,
            x_symbols: 2,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Dark Salvation").unwrap(), &SPELL)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let card = put(&mut g, p, "Dark Salvation", Zone::Hand);
        let fuel = ["Swamp", "Opt", "Grizzly Bears", "Shock", "Plains"]
            .map(|name| put(&mut g, p, name, Zone::Graveyard));
        g.state.players[p.index()].mana = [0; 6];
        reject(&mut g, Action::AnnounceCast { card });
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, Action::ChooseX { value: 3 });
        act(&mut g, Action::ChooseX { value: 2 });
        act(&mut g, Action::BeginDelve);
        act(&mut g, Action::ChooseCastCost { clause: 0 });
        for &id in &fuel[..4] {
            let object = g.object_ref(id);
            act(&mut g, Action::ChooseDelver { object });
        }
        let unused = g.object_ref(fuel[4]);
        reject(&mut g, Action::ChooseDelver { object: unused });
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        settle(&mut g);
        assert_eq!(g.object_view(fuel[4]).zone, Zone::Graveyard);
        for &id in &fuel[..4] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(
            g.observe(p)
                .objects
                .iter()
                .filter(|o| o.is_token() && o.tapped && o.controller == p)
                .count(),
            2
        );
    }
}
