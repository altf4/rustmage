use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
            predicates: &[],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::ChosenCostCreaturePower,
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyard,
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn graveyard_exile_cost_freezes_power_for_a_battlefield_damage_batch() {
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SWEEP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let donor = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Aegis Turtle", Zone::Battlefield);

    act(&mut game, Action::AnnounceCast { card: spell });
    let object = game.object_ref(land);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    game.move_object(donor, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).damage, 3);
    assert_eq!(game.state.players[player.other().index()].life, 20);
}
