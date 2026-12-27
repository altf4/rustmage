//! Shared resolution and turn rules needed by the Azorius set scenarios.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MAIN_PHASE_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastDuringOwnMainPhase,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
const INSTANT_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CasterMainPhase {
                filter: &CastFilter::Instant,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn addendum_aura_uses_exact_cast_history_at_entry_and_trigger_resolution() {
    let aura_card = named("Stasis Field");
    let _rules = fixture_rules::activate(&[(aura_card, &MAIN_PHASE_AURA)]);
    for player in [Player::P0, Player::P1] {
        for (active, cast_step, entry_step, qualifies) in [
            (player, Step::Main1, Step::End, true),
            (player, Step::Main2, Step::End, true),
            (player, Step::Upkeep, Step::Main1, false),
            (player.other(), Step::Main1, Step::Main2, false),
        ] {
            let mut game = scenario(active);
            let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            let aura = spawn(&mut game, player, aura_card, Zone::Hand);
            game.state.step = cast_step;
            if active == player {
                let shock = put(&mut game, player, "Shock", Zone::Hand);
                cast(&mut game, shock, Some(Target::Player(player.other())));
            } else {
                act(&mut game, Action::Pass);
            }
            cast(&mut game, aura, Some(Target::Card(creature)));
            game.state.step = entry_step;
            pass_pair(&mut game);
            assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
            assert_eq!(
                game.state
                    .stack
                    .iter()
                    .any(|row| matches!(row.kind, StackKind::TriggeredAbility { .. })),
                qualifies
            );
            settle(&mut game);
            assert_eq!(
                game.keywords(creature).contains(Keywords::LIFELINK),
                qualifies
            );

            game.move_object(aura, Zone::Exile);
            game.state.step = Step::Main1;
            let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
            let mut entry = game.entry_move(aura, Zone::Battlefield, false);
            entry.attachment = Some(game.object_ref(second));
            game.stage_entries(vec![entry], None);
            game.advance_entries();
            game.prepare_triggers();
            assert!(game.state.stack.is_empty());
            assert!(!game.keywords(second).contains(Keywords::LIFELINK));
        }
    }
}

#[test]
fn addendum_aura_copy_enters_without_inheriting_the_original_cast() {
    let aura_card = named("Stasis Field");
    let copier_card = named("Giant Growth");
    let _rules =
        fixture_rules::activate(&[(aura_card, &MAIN_PHASE_AURA), (copier_card, &COPY_SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let aura = spawn(&mut game, player, aura_card, Zone::Hand);
    let copier = spawn(&mut game, player, copier_card, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    cast(&mut game, copier, Some(Target::Spell(aura)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copy = copy.source.unwrap().id;
    pass_pair(&mut game);
    assert_eq!(game.object_view(copy).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    assert!(!game.keywords(creature).contains(Keywords::LIFELINK));
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::LIFELINK));
}

#[test]
fn main_phase_cast_observer_matches_its_controllers_instants_with_a_nonempty_stack() {
    let provider = named("Phyrexian Arena");
    let _rules = fixture_rules::activate(&[(provider, &INSTANT_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let sorcery = put(&mut game, player, "Divination", Zone::Hand);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let opposing = put(&mut game, player.other(), "Shock", Zone::Hand);
        cast(&mut game, sorcery, None);
        assert_eq!(game.state.stack.len(), 1);
        let mut off_phase = game.clone();
        off_phase.state.step = Step::Upkeep;
        cast(&mut off_phase, shock, Some(Target::Player(player.other())));
        settle(&mut off_phase);
        assert_eq!(off_phase.state.players[player.index()].life, 20);

        act(&mut game, Action::Pass);
        cast(&mut game, opposing, Some(Target::Player(player)));
        assert_eq!(game.state.stack.len(), 2);
        act(&mut game, Action::Pass);
        cast(&mut game, shock, Some(Target::Player(player.other())));
        assert_eq!(game.state.stack.len(), 4);
        game.state.step = Step::End;
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 19);
    }
}

#[test]
fn opening_reveals_are_public_and_schedule_separate_private_scries_for_each_seat() {
    const REVEALER: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(3)],
        }],
        extras: &CardExtras {
            opening_hand_upkeep_trigger: Some(0),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let revealer = named("Air Elemental");
    let _rules = fixture_rules::activate(&[(revealer, &REVEALER)]);
    for starter in [Player::P0, Player::P1] {
        let mut game = Game::new(Config {
            decks: [vec![revealer; 12], vec![revealer; 12]],
            seed: 20261226,
            starting_player: starter,
            deck_rules: DeckRules::Freeform,
        })
        .unwrap();
        act(&mut game, Action::Keep);
        act(&mut game, Action::Keep);
        let mut reveals = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::RevealOpeningHand { object } => Some(object),
                _ => None,
            });
        let first = reveals.next().unwrap();
        let second = reveals.next().unwrap();
        let declined = reveals.next().unwrap();
        assert!(game.observe(starter.other()).known_hand.is_empty());
        let choice = Action::RevealOpeningHand { object: first };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(starter, indexed.revision(), index)
            .unwrap();
        act(&mut game, choice.clone());
        assert!(game.snapshot() == indexed.snapshot());
        reject(&mut game, choice);
        let public = game.observe(starter.other());
        assert_eq!(public.known_hand, [first]);
        assert!(public.objects.iter().any(|card| card.reference == first));
        assert!(public.objects.iter().all(|card| card.reference != declined));
        assert_eq!(game.object_view(first.card).zone, Zone::Hand);
        act(&mut game, Action::RevealOpeningHand { object: second });
        assert!(game.state.stack.is_empty());
        act(&mut game, Action::FinishOpeningHand);
        let opponent = starter.other();
        assert_eq!(game.actor(), Some(opponent));
        let their_card = game
            .legal_actions()
            .into_iter()
            .find_map(|action| match action {
                Action::RevealOpeningHand { object } => Some(object),
                _ => None,
            })
            .unwrap();
        act(&mut game, Action::RevealOpeningHand { object: their_card });
        act(&mut game, Action::FinishOpeningHand);
        assert_eq!(game.state.step, Step::Upkeep);
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });

        let top = game.top_library_card(starter).unwrap();
        scry_and_keep(&mut game, starter, top);
        assert_eq!(game.state.stack.len(), 1);
        scry_and_keep(&mut game, starter, top);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.observe(opponent).delayed_steps.unwrap().len(), 1);

        // The second seat's trigger survives its revealed source leaving hand.
        game.move_object(their_card.card, Zone::Graveyard);
        for _ in 0..40 {
            if game.state.active == opponent && game.state.step == Step::Upkeep {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::Discard { .. }
                )
            });
        }
        assert_eq!(game.state.active, opponent);
        assert_eq!(game.state.step, Step::Upkeep);
        let top = game.top_library_card(opponent).unwrap();
        scry_and_keep(&mut game, opponent, top);
        assert!(game.observe(starter).delayed_steps.is_none());
    }
}

fn scry_and_keep(game: &mut Game, player: Player, top: CardId) {
    pass_pair(game);
    let choice = game.observe(player).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), 3);
    assert!(choice.remaining.iter().any(|row| row.id == top));
    assert!(game.observe(player.other()).library_choice.is_none());
    let remaining: Vec<_> = choice
        .remaining
        .into_iter()
        .map(|row| row.id)
        .filter(|&id| id != top)
        .collect();
    // The first card assigned to the top is the next one seen there.
    for card in std::iter::once(top).chain(remaining) {
        act(
            game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Top,
            },
        );
    }
    assert_eq!(game.top_library_card(player), Some(top));
}
