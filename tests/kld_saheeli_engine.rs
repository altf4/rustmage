//! Play the shared exact copy recipe with a copiable type and separate cleanup.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const COPY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -2,
        TargetPlan::Single(TargetSpec::one(TargetRule::your_permanent(
            ARTIFACT_KIND | CREATURE_KIND,
        ))),
        &[Instruction::CreateTemporaryCopiesOfEachTarget {
            exceptions: CopyExceptions::ARTIFACT,
            keywords: Keywords::HASTE,
            exile_ability: 0,
        }],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn copy_tokens(game: &Game, definition: Card) -> Vec<ObjectRef> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|&(id, object)| {
            object.zone == Zone::Battlefield
                && object.is_token()
                && game.object_view(id as CardId).card == definition
        })
        .map(|(id, _)| game.object_ref(id as CardId))
        .collect()
}

fn reach_end_step(game: &mut Game) {
    for _ in 0..32 {
        if game.state.step == Step::End {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("end step was not reached");
}

#[test]
fn the_artifact_exception_is_copiable_and_the_haste_and_exile_are_independent() {
    let definition = named("Saheeli, Sublime Artificer");
    let _rules = fixture_rules::activate(&[(definition, &COPY), (Card::Counterspell, &COUNTER)]);
    for (player, count) in [(Player::P0, 1), (Player::P1, 2)] {
        let other = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 3);
        if count == 2 {
            put(&mut game, player, "Anointed Procession", Zone::Battlefield);
        }
        let original = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let artifact = put(&mut game, player, "Mind Stone", Zone::Battlefield);
        let enemy = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
        let islands = [
            put(&mut game, other, "Island", Zone::Battlefield),
            put(&mut game, other, "Island", Zone::Battlefield),
        ];
        let counter = spawn(&mut game, other, Card::Counterspell, Zone::Hand);
        let duplicate = put(&mut game, player, "Quasiduplicate", Zone::Hand);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        let to_artifact = Action::ChooseTarget {
            target: Target::Card(artifact),
        };
        let mut artifact_branch = game.clone();
        act(&mut artifact_branch, to_artifact);
        pay(&mut artifact_branch);
        settle(&mut artifact_branch);
        let copied_artifacts = copy_tokens(&artifact_branch, named("Mind Stone"));
        assert_eq!(copied_artifacts.len(), count);
        for object in copied_artifacts {
            let view = artifact_branch.object_view(object.card);
            assert_eq!(view.kinds & (ARTIFACT_KIND | CREATURE_KIND), ARTIFACT_KIND);
            assert!(view.keywords.contains(Keywords::HASTE));
        }

        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(original),
            },
        );
        pay(&mut game);
        game.move_object(source, Zone::Exile);
        settle(&mut game);
        let originals = copy_tokens(&game, named("Grizzly Bears"));
        assert_eq!(originals.len(), count);
        for object in &originals {
            let view = game.object_view(object.card);
            assert_eq!(
                view.kinds & (ARTIFACT_KIND | CREATURE_KIND),
                ARTIFACT_KIND | CREATURE_KIND
            );
            assert!(view.keywords.contains(Keywords::HASTE));
        }
        cast(&mut game, duplicate, Some(Target::Card(originals[0].card)));
        settle(&mut game);
        let copies: Vec<_> = copy_tokens(&game, named("Grizzly Bears"))
            .into_iter()
            .filter(|object| !originals.contains(object))
            .collect();
        assert_eq!(copies.len(), count);
        for object in &copies {
            let view = game.object_view(object.card);
            assert_eq!(
                view.kinds & (ARTIFACT_KIND | CREATURE_KIND),
                ARTIFACT_KIND | CREATURE_KIND
            );
            assert!(!view.keywords.contains(Keywords::HASTE));
        }

        reach_end_step(&mut game);
        let cleanup = game.state.stack.last().unwrap().id;
        let mut countered = game.clone();
        act(&mut countered, Action::Pass);
        for island in islands {
            act(&mut countered, Action::TapMana { card: island });
        }
        cast(&mut countered, counter, Some(Target::Stack(cleanup)));
        settle(&mut countered);
        for object in &originals {
            assert_eq!(countered.object_view(object.card).zone, Zone::Battlefield);
        }
        settle(&mut game);
        for object in &originals {
            assert!(!game.on_battlefield(object.card));
        }
        for object in &copies {
            assert_eq!(game.object_view(object.card).reference, *object);
            assert!(game.on_battlefield(object.card));
        }
        assert!(game.on_battlefield(original));
    }
}
