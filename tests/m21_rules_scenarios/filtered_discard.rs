//! Private disjunctive hand costs use ordinary discard funding and commitment.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FILTERED_ACTIVATION: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[CostMatch::Kinds(2), CostMatch::Subtype("Shrine")],
                },
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Creature),
        program: &[Instruction::Damage(1)],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};

fn discard(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn commit(game: &mut Game, mana: CardId, target: CardId, card: CardId) {
    assert_eq!(game.object_view(card).zone, Zone::Hand);
    act(game, Action::TapMana { card: mana });
    pay(game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    settle(game);
    assert_eq!(game.object_view(target).damage, 1);
}

#[test]
fn land_or_shrine_discard_is_private_legal_and_committed_as_an_ordinary_cost() {
    let source_definition = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(source_definition, &FILTERED_ACTIVATION)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut root = scenario(player);
        let source = put(&mut root, player, "Short Bow", Zone::Battlefield);
        let target = put(&mut root, opponent, "Hill Giant", Zone::Battlefield);
        let name_only = put(&mut root, player, "Shrine Steward", Zone::Hand);
        let back_land = put(&mut root, player, "Skyclave Cleric", Zone::Hand);
        let foreign = put(&mut root, opponent, "Forest", Zone::Hand);
        put(&mut root, opponent, "Rest in Peace", Zone::Battlefield);
        root.state.players[player.index()].mana = [0; 6];
        let mana = put(&mut root, player, "Swamp", Zone::Battlefield);
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut root, activate.clone());

        let land = put(&mut root, player, "Forest", Zone::Hand);
        let shrine = put(
            &mut root,
            player,
            "Go-Shintai of Hidden Cruelty",
            Zone::Hand,
        );
        act(&mut root, activate);
        act(
            &mut root,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        assert!(matches!(root.state.pending, Pending::AdditionalCost { .. }));
        assert!(root.observe(opponent).additional_cost.is_none());
        for invalid in [name_only, back_land, foreign] {
            let action = discard(&root, invalid);
            reject(&mut root, action);
        }

        let checkpoint = root.snapshot();
        for card in [land, shrine] {
            let action = discard(&root, card);
            let index = root
                .legal_actions()
                .iter()
                .position(|candidate| *candidate == action)
                .unwrap();
            let mut raw = root.clone();
            let mut indexed = root.clone();
            assert_eq!(
                indexed.apply_index(opponent, root.revision(), index),
                Err(Error::WrongActor)
            );
            assert_eq!(indexed.snapshot(), checkpoint);
            indexed.apply_index(player, root.revision(), index).unwrap();
            act(&mut raw, action);
            assert_eq!(raw.snapshot(), indexed.snapshot());
            assert!(raw.observe(opponent).additional_cost.is_none());
            commit(&mut raw, mana, target, card);
            commit(&mut indexed, mana, target, card);
            assert_eq!(raw.snapshot(), indexed.snapshot());
            indexed.restore(&checkpoint).unwrap();
            assert_eq!(indexed.object_view(card).zone, Zone::Hand);
        }
    }
}
