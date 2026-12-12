use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GROW: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost {
        generic: 2,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrowAttachedByAbilityResolutions],
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        GROW,
        ActivatedAbility {
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::AttachSource],
            cost: ActivationCost::ZERO,
            sorcery: true,
            ..GROW
        },
    ],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Ability),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};

fn use_ability(game: &mut Game, card: CardId, index: u16, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: index,
            counter_payment: Counters::default(),
        },
    );
    if let Some(id) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn repeated_ability_resolutions_include_copies_and_unattached_resolutions_for_one_incarnation() {
    let player = Player::P0;
    let artifact = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EQUIPMENT), (Card::Shock, &COPY)]);
    let mut game = scenario(player);
    let equipment = spawn(&mut game, player, artifact, Zone::Battlefield);
    let a = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let b = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    use_ability(&mut game, equipment, 0, None);
    settle(&mut game); // resolution 1, no bearer
    use_ability(&mut game, equipment, 1, Some(a));
    settle(&mut game);
    use_ability(&mut game, equipment, 0, None);
    let activation = game.state.stack.last().unwrap().id;
    let copy_spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, copy_spell, Some(Target::Stack(activation)));
    settle(&mut game);
    assert_eq!(stats(&game, a), (7, 2)); // +2 for the copy, +3 for the original
    use_ability(&mut game, equipment, 1, Some(b));
    settle(&mut game);
    use_ability(&mut game, equipment, 0, None);
    let saved = game.snapshot();
    game.move_object(equipment, Zone::Exile);
    settle(&mut game);
    assert_eq!(stats(&game, b), (6, 2)); // exact bearer from source LKI
    game.restore(&saved).unwrap();
    settle(&mut game);
    assert_eq!(stats(&game, a), (7, 2));
    assert_eq!(stats(&game, b), (6, 2));
    game.move_object(equipment, Zone::Hand);
    game.move_object(equipment, Zone::Battlefield);
    use_ability(&mut game, equipment, 1, Some(b));
    settle(&mut game);
    use_ability(&mut game, equipment, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, b), (7, 2)); // new incarnation starts with +1
}
