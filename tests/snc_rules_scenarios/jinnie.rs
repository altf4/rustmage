//! One optional recipe replaces a whole token event while preserving instructions.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CAT: Card = Card::from_catalogue_id(5252);
const DOG: Card = Card::from_catalogue_id(5256);
const FOOD: Card = Card::from_catalogue_id(5246);
const WHOLE_BATCH: ReplacementSpec = ReplacementSpec::MayReplaceTokensWithOneOf(&[CAT, DOG]);
const PLAYER_CHOICE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, WHOLE_BATCH)],
    }],
    extras: &CardExtras {
        replacement_effects: &[WHOLE_BATCH],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: FOOD,
                amount: 2,
                tapped: true,
            },
            TokenGroupView {
                token: Card::DrakeToken,
                amount: 1,
                tapped: false,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateSizedAttackingToken {
            token: Card::DrakeToken,
            size: ResolvedStatValue::SourcePower,
        }],
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn tokens(game: &Game, player: Player) -> Vec<ObjectView> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, card)| {
            card.zone == Zone::Battlefield && card.is_token() && card.controller == player
        })
        .map(|(index, _)| game.object_view(index as CardId))
        .collect()
}

fn reach_token_replacement(game: &mut Game) {
    for _ in 0..16 {
        if matches!(game.state.pending, Pending::Replacement { .. }) {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("token replacement did not become pending");
}

#[test]
fn each_recipe_or_decline_is_independent_and_preserves_the_tapped_groups() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PLAYER_CHOICE), (card("Opt"), &MIXED)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        reach_token_replacement(&mut game);
        reject(
            &mut game,
            Action::ChooseToken {
                token: Card::DrakeToken,
            },
        );
        reject(&mut game, Action::ChooseOptional { accept: true });
        let saved = game.snapshot();
        for chosen in [Some(CAT), Some(DOG), None] {
            let mut raw = game.clone();
            let mut indexed = game.clone();
            let action = chosen.map_or(Action::ChooseOptional { accept: false }, |token| {
                Action::ChooseToken { token }
            });
            assert_eq!(
                raw.apply(player.other(), action.clone()),
                Err(Error::WrongActor)
            );
            let index = raw
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut raw, action);
            assert_eq!(raw.snapshot(), indexed.snapshot());
            settle(&mut raw);
            let created = tokens(&raw, player);
            assert_eq!(created.len(), 3);
            assert_eq!(created.iter().filter(|token| token.tapped).count(), 2);
            if let Some(recipe) = chosen {
                assert!(created.iter().all(|token| token.card == recipe));
            } else {
                assert_eq!(created.iter().filter(|token| token.card == FOOD).count(), 2);
                assert_eq!(
                    created
                        .iter()
                        .filter(|token| token.card == Card::DrakeToken)
                        .count(),
                    1
                );
            }
            indexed.restore(&saved).unwrap();
            assert!(tokens(&indexed, player).is_empty());
        }
    }
}

#[test]
fn the_affected_player_orders_whole_replacement_with_the_creature_token_multiplier() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PLAYER_CHOICE), (card("Opt"), &MIXED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let chooser = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let multiplier = put(
        &mut game,
        player,
        "Ojer Taq, Deepest Foundation",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    reach_token_replacement(&mut game);
    for (first, count, tapped) in [(chooser, 9, 6), (multiplier, 5, 2)] {
        let mut branch = game.clone();
        let selected = Action::ChooseReplacement {
            source: branch.object_ref(first),
            ability: 0,
        };
        act(&mut branch, selected);
        act(&mut branch, Action::ChooseToken { token: CAT });
        settle(&mut branch);
        let created = tokens(&branch, player);
        assert_eq!(created.len(), count);
        assert_eq!(created.iter().filter(|token| token.tapped).count(), tapped);
        assert!(created.iter().all(|token| token.card == CAT));
    }
}

#[test]
fn replacement_drops_sampled_creature_stats_but_keeps_tapped_and_attacking() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PLAYER_CHOICE),
        (Card::HillGiant, &ATTACKER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    reach_token_replacement(&mut game);
    act(&mut game, Action::ChooseToken { token: CAT });
    if matches!(game.state.pending, Pending::EntryAttackingDefender { .. }) {
        choose(&mut game, |a| {
            matches!(a, Action::ChooseEntryAttackingDefender { .. })
        });
    }
    settle(&mut game);
    let created = tokens(&game, player);
    assert_eq!(created.len(), 1);
    assert_eq!(created[0].card, CAT);
    assert_eq!(stats(&game, created[0].id), (1, 1));
    assert!(created[0].tapped);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|row| row.card == created[0].id)
    );
}
