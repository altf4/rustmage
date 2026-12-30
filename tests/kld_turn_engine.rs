//! Turn-based untap restrictions and exact Crew contribution rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const EMBLEM: Card = Card::from_catalogue_id(6080);
const LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentUntapStepLimit(2)],
    }],
    ..CardRules::EMPTY
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -7,
        TargetPlan::NONE,
        &[Instruction::CreateEmblem(EMBLEM)],
    )],
    ..CardRules::EMPTY
};
macro_rules! untap_rule {
    ($rule:expr) => {
        CardRules {
            effect: Effect::Creature(2, 2),
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[$rule],
            }],
            ..CardRules::EMPTY
        }
    };
}

const SKIP: CardRules = untap_rule!(StaticAbilityFragment::MaySkipOwnUntap);
const LOCK: CardRules = untap_rule!(StaticAbilityFragment::SelfUntap(
    UntapRestriction::ControllerStep,
));
const OTHER_STEP: CardRules = untap_rule!(StaticAbilityFragment::UntapDuringOtherUntapSteps);
const AURA_LOCK: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate(source: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    }
}

fn advance_to_upkeep_or_choice(game: &mut Game, active: Player) {
    for _ in 0..64 {
        if game.state.active == active && matches!(game.state.step, Step::Untap | Step::Upkeep) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("untap step was not reached");
}

fn choose_untap(game: &Game, object: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(object),
    }
}

fn choices(game: &Game) -> Vec<ObjectRef> {
    game.legal_actions()
        .iter()
        .filter_map(|action| match action {
            Action::ChooseEffectObject { object } => Some(*object),
            _ => None,
        })
        .collect()
}

#[test]
fn opponent_chooses_exact_untaps_then_stun_and_other_untaps_commit_together() {
    let walker_card = named("Gideon of the Trials");
    let _rules = fixture_rules::activate(&[
        (EMBLEM, &LIMIT),
        (walker_card, &WALKER),
        (named("Bear Cub"), &SKIP),
        (named("Healer's Hawk"), &LOCK),
        (named("Hill Giant"), &OTHER_STEP),
        (named("Pacifism"), &AURA_LOCK),
    ]);
    for active in [Player::P0, Player::P1] {
        let controller = active.other();
        let mut game = scenario(controller);
        for _ in 0..2 {
            let walker = spawn(&mut game, controller, walker_card, Zone::Battlefield);
            game.add_counter(walker, CounterKind::Loyalty, 7);
            act(&mut game, activate(walker, 0));
            pay(&mut game);
            settle(&mut game);
        }
        let skip = put(&mut game, active, "Bear Cub", Zone::Battlefield);
        let locked = put(&mut game, active, "Healer's Hawk", Zone::Battlefield);
        let attached_lock = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut game, controller, "Pacifism", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(attached_lock)));
        settle(&mut game);
        let first = put(&mut game, active, "Mountain", Zone::Battlefield);
        let stunned = put(&mut game, active, "Forest", Zone::Battlefield);
        let last = put(&mut game, active, "Plains", Zone::Battlefield);
        let already_untapped = put(&mut game, active, "Island", Zone::Battlefield);
        let off_turn = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
        let not_choosing = put(&mut game, controller, "Forest", Zone::Battlefield);
        game.tap_objects_as(active, &[skip, locked, attached_lock, first, stunned, last]);
        game.tap_objects_as(controller, &[off_turn, not_choosing]);
        game.add_counter(stunned, CounterKind::Stun, 1);
        game.add_counter(locked, CounterKind::Stun, 1);
        game.add_counter(attached_lock, CounterKind::Stun, 1);

        let mut short = game.clone();
        short.state.objects[last as usize].tapped = false;
        advance_to_upkeep_or_choice(&mut short, active);
        act(&mut short, Action::ChooseOptional { accept: false });
        assert_eq!(short.state.step, Step::Upkeep);
        assert!(!short.object_view(first).tapped);
        assert_eq!(short.counter_count(stunned, CounterKind::Stun), 0);

        advance_to_upkeep_or_choice(&mut game, active);
        assert_eq!(game.state.step, Step::Untap);
        assert_eq!(
            game.observe(active).untap_choice,
            Some(game.object_ref(skip))
        );
        act(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(
            game.state.step,
            Step::Untap,
            "emblem requires the opponent's choice"
        );
        assert_eq!(game.actor(), Some(active));
        assert_eq!(
            choices(&game),
            [first, stunned, last].map(|id| game.object_ref(id))
        );
        for id in [
            skip,
            locked,
            attached_lock,
            already_untapped,
            off_turn,
            not_choosing,
        ] {
            let action = choose_untap(&game, id);
            reject(&mut game, action);
        }
        reject(&mut game, Action::Pass);
        reject(&mut game, Action::FinishEffectChoice);

        let before = game.snapshot();
        let first_choice = choose_untap(&game, stunned);
        assert_eq!(
            game.apply(controller, first_choice.clone()),
            Err(Error::WrongActor)
        );
        assert_eq!(game.snapshot(), before);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == first_choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(active, indexed.revision(), index)
            .unwrap();
        act(&mut game, first_choice);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert!(game.object_view(off_turn).tapped);
        assert!(game.object_view(stunned).tapped);
        assert_eq!(game.counter_count(stunned, CounterKind::Stun), 1);
        assert_eq!(choices(&game), [first, last].map(|id| game.object_ref(id)));

        let last_choice = choose_untap(&game, first);
        act(&mut game, last_choice);
        assert_eq!(game.state.step, Step::Upkeep);
        assert!(!game.object_view(first).tapped);
        assert!(!game.object_view(off_turn).tapped);
        for id in [stunned, last, locked, attached_lock, skip, not_choosing] {
            assert!(game.object_view(id).tapped);
        }
        assert_eq!(game.counter_count(stunned, CounterKind::Stun), 0);
        assert_eq!(game.counter_count(locked, CounterKind::Stun), 1);
        assert_eq!(game.counter_count(attached_lock, CounterKind::Stun), 1);

        indexed.restore(&before).unwrap();
        for id in [last, first] {
            let action = choose_untap(&indexed, id);
            act(&mut indexed, action);
        }
        assert_eq!(indexed.state.step, Step::Upkeep);
        assert!(!indexed.object_view(last).tapped);
        assert!(!indexed.object_view(first).tapped);
        assert_eq!(indexed.counter_count(stunned, CounterKind::Stun), 1);
    }
}

const VEHICLE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::NONE,
            &[Instruction::Crew { minimum: 3 }],
        ),
        ActivatedAbility::saddle::<3>(),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CrewLoyaltyAlternative],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PILOT: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCrewsVehicle,
        &[
            Instruction::gain_life(1),
            Instruction::grow(Subject::Entering, 1, 1),
        ],
    )],
    ..CardRules::EMPTY
};
const MOUNT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[Instruction::AnimateTargetsUntilNextTurn {
            creature_types: AnimationCreatureTypes::Additional(&["Mount"]),
            base: (4, 4),
            keywords: Keywords::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const ARREST: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCannotCrewVehicles],
    }],
    ..CardRules::EMPTY
};
const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ABILITY), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

#[test]
fn only_crewing_the_exact_vehicle_triggers_even_if_its_ability_is_countered() {
    let vehicle_card = named("Irontread Crusher");
    let _rules = fixture_rules::activate(&[
        (vehicle_card, &VEHICLE),
        (named("Bear Cub"), &PILOT),
        (named("Opt"), &MOUNT),
        (Card::Counterspell, &COUNTER_ABILITY),
    ]);
    let actor = Player::P1;
    let mut game = scenario(actor);
    let vehicle = spawn(&mut game, actor, vehicle_card, Zone::Battlefield);
    let pilot = put(&mut game, actor, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, actor, "Gideon of the Trials", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 2);
    let animation = spawn(&mut game, actor, named("Opt"), Zone::Hand);
    cast(&mut game, animation, Some(Target::Card(vehicle)));
    settle(&mut game);
    let hybrid = game.object_view(vehicle);
    assert!(hybrid.has_subtype("Vehicle") && hybrid.has_subtype("Mount"));
    let life = game.state.players[actor.index()].life;

    let mut saddled = game.clone();
    act(&mut saddled, activate(vehicle, 1));
    act(
        &mut saddled,
        Action::ChooseSaddler {
            object: game.object_ref(pilot),
        },
    );
    act(&mut saddled, Action::FinishSaddle);
    settle(&mut saddled);
    assert!(saddled.object_view(pilot).tapped);
    assert_eq!(saddled.state.players[actor.index()].life, life);

    let mut ordinary = game.clone();
    ordinary.tap_objects_as(actor, &[pilot]);
    settle(&mut ordinary);
    assert_eq!(ordinary.state.players[actor.index()].life, life);

    let mut loyalty = game.clone();
    act(&mut loyalty, activate(vehicle, 0));
    act(
        &mut loyalty,
        Action::ChooseAdditionalCost {
            object: game.object_ref(walker),
        },
    );
    settle(&mut loyalty);
    assert!(!loyalty.object_view(pilot).tapped);
    assert_eq!(loyalty.state.players[actor.index()].life, life);

    act(&mut game, activate(vehicle, 0));
    let pick = Action::ChooseCrewer {
        object: game.object_ref(pilot),
    };
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == pick)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(&mut game, pick.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, pick);
    assert_eq!(indexed.snapshot(), game.snapshot());
    act(&mut game, Action::FinishCrew);
    let crew = game
        .state
        .stack
        .iter()
        .find(|item| item.crew.is_some())
        .unwrap()
        .id;
    assert!(game.object_view(pilot).tapped);
    assert!(
        game.state
            .stack
            .iter()
            .any(|item| item.entering_object == Some(game.object_ref(vehicle)))
    );
    act(&mut game, Action::Pass);
    let counter = spawn(&mut game, actor.other(), Card::Counterspell, Zone::Hand);
    cast(&mut game, counter, Some(Target::Stack(crew)));
    settle(&mut game);
    assert_eq!(game.state.players[actor.index()].life, life + 1);
    assert_eq!(game.stats(vehicle).power, 5);
}

#[test]
fn restriction_checks_the_exact_attachment_and_blocks_crew_but_not_saddle() {
    let vehicle_card = named("Irontread Crusher");
    let aura = named("Pacifism");
    let _rules = fixture_rules::activate(&[
        (vehicle_card, &VEHICLE),
        (aura, &ARREST),
        (named("Opt"), &MOUNT),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let vehicle = spawn(&mut game, actor, vehicle_card, Zone::Battlefield);
    let pilot = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    let aura = spawn(&mut game, actor, aura, Zone::Hand);
    let animation = spawn(&mut game, actor, named("Opt"), Zone::Hand);
    cast(&mut game, animation, Some(Target::Card(vehicle)));
    settle(&mut game);
    cast(&mut game, aura, Some(Target::Card(pilot)));
    settle(&mut game);
    reject(&mut game, activate(vehicle, 0));
    act(&mut game, activate(vehicle, 1));
    let pilot_ref = game.object_ref(pilot);
    act(&mut game, Action::ChooseSaddler { object: pilot_ref });
    act(&mut game, Action::FinishSaddle);
    settle(&mut game);
    assert!(game.object_view(pilot).tapped);
}

#[test]
fn crew_attachment_checks_keep_the_wide_menu_and_exact_funding_linear() {
    fn menu_cutoff(width: usize, vehicle_card: Card, aura_card: Card) -> usize {
        let actor = Player::P0;
        let mut game = scenario(actor);
        let vehicle = spawn(&mut game, actor, vehicle_card, Zone::Battlefield);
        for _ in 0..width {
            let blocked = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
            let aura = spawn(&mut game, actor.other(), aura_card, Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(game.object_ref(blocked));
        }
        let legal: Vec<_> = (0..width)
            .map(|_| {
                let pilot = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
                Action::ChooseCrewer {
                    object: game.object_ref(pilot),
                }
            })
            .collect();
        act(&mut game, activate(vehicle, 0));
        assert_eq!(
            game.legal_actions()
                .into_iter()
                .filter(|action| matches!(action, Action::ChooseCrewer { .. }))
                .collect::<Vec<_>>(),
            legal,
        );
        let last = legal.last().unwrap();
        let (mut low, mut high) = (0, 1 << 24);
        while low < high {
            let next = (low + high) / 2;
            Game::limit_next_legality_check(next);
            if game.legal_action_space().choices.contains(last) {
                high = next;
            } else {
                low = next + 1;
            }
        }
        let mut raw = game;
        Game::limit_next_legality_check(low);
        assert_eq!(raw.apply(actor, last.clone()), Ok(()));
        act(&mut raw, Action::FinishCrew);
        assert!(raw.state.stack.iter().any(|item| item.crew.is_some()));
        low
    }

    let vehicle_card = named("Irontread Crusher");
    let aura_card = named("Pacifism");
    let _rules = fixture_rules::activate(&[(vehicle_card, &VEHICLE), (aura_card, &ARREST)]);
    let small = menu_cutoff(12, vehicle_card, aura_card);
    let wide = menu_cutoff(48, vehicle_card, aura_card);
    assert!(wide <= 5 * small, "Crew menu work grew {small} to {wide}");
}

#[test]
fn off_turn_untap_commits_restrictions_once_across_independent_widths() {
    const MUSE: CardRules = CardRules {
        effect: Effect::Creature(2, 4),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::UntapControlledPermanentsDuringOtherUntapSteps],
        }],
        ..CardRules::EMPTY
    };
    const ALL_STEPS: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedUntap(UntapRestriction::All)],
        }],
        ..AURA_LOCK
    };

    fn attach(game: &mut Game, player: Player, aura: Card, recipient: CardId) {
        let id = spawn(game, player, aura, Zone::Battlefield);
        game.state.objects[id as usize].attached_to = Some(game.object_ref(recipient));
    }

    let muse = named("Hill Giant");
    let all_steps = named("Pacifism");
    let own_step = named("Frogify");
    let _rules = fixture_rules::activate(&[
        (muse, &MUSE),
        (all_steps, &ALL_STEPS),
        (own_step, &AURA_LOCK),
    ]);
    for active in [Player::P0, Player::P1] {
        for (recipients, attachments) in [(8, 8), (32, 8), (8, 32), (32, 32)] {
            let inactive = active.other();
            let mut game = scenario(inactive);
            spawn(&mut game, inactive, muse, Zone::Battlefield);
            let off_turn: Vec<_> = (0..recipients)
                .map(|_| put(&mut game, inactive, "Grizzly Bears", Zone::Battlefield))
                .collect();
            for _ in 0..attachments {
                let unrelated = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
                attach(&mut game, active, own_step, unrelated);
            }
            let active_land = put(&mut game, active, "Forest", Zone::Battlefield);
            attach(&mut game, active, all_steps, off_turn[0]);
            attach(&mut game, active, own_step, off_turn[1]);
            game.tap_objects_as(inactive, &off_turn);
            game.tap_objects_as(active, &[active_land]);
            game.add_counter(off_turn[2], CounterKind::Stun, 1);

            Game::take_untap_attachment_rows();
            advance_to_upkeep_or_choice(&mut game, active);
            let work = Game::take_untap_attachment_rows();
            assert_eq!(game.state.step, Step::Upkeep);
            assert!(!game.object_view(active_land).tapped);
            assert!(game.object_view(off_turn[0]).tapped, "all-step restriction");
            assert!(
                !game.object_view(off_turn[1]).tapped,
                "controller-step restriction"
            );
            assert!(game.object_view(off_turn[2]).tapped);
            assert_eq!(game.counter_count(off_turn[2], CounterKind::Stun), 0);
            for &id in &off_turn[3..] {
                assert!(!game.object_view(id).tapped);
            }
            assert!(
                (attachments + 2..=2 * (attachments + 2)).contains(&work),
                "{recipients} off-turn recipients, {attachments} extra attachments, {work} attachment reads"
            );
        }
    }
}

#[test]
fn crew_does_not_revisit_unrelated_opposing_static_rules_per_contributor() {
    let actor = Player::P0;
    let vehicle_card = named("Irontread Crusher");
    let _rules = fixture_rules::activate(&[(vehicle_card, &VEHICLE)]);
    for (creatures, restrictions) in [(8, 8), (32, 8), (8, 32), (32, 32)] {
        let mut game = scenario(actor);
        let vehicle = spawn(&mut game, actor, vehicle_card, Zone::Battlefield);
        for _ in 0..restrictions {
            put(&mut game, actor.other(), "Rule of Law", Zone::Battlefield);
        }
        let choices: Vec<_> = (0..creatures)
            .map(|_| {
                let pilot = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
                Action::ChooseCrewer {
                    object: game.object_ref(pilot),
                }
            })
            .collect();
        act(&mut game, activate(vehicle, 0));
        Game::take_layered_stat_work();
        Game::take_contributor_keyword_rows();
        let offered: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseCrewer { .. }))
            .collect();
        let (stat_rows, _) = Game::take_layered_stat_work();
        let keyword_rows = Game::take_contributor_keyword_rows();
        assert_eq!(offered, choices);

        let action = choices.last().unwrap().clone();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|offered| *offered == action)
            .unwrap();
        indexed
            .apply_index(actor, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        act(&mut game, Action::FinishCrew);
        assert_eq!(
            game.state
                .stack
                .last()
                .unwrap()
                .crew
                .as_ref()
                .unwrap()
                .paid_power,
            Some(3)
        );

        let allowance = creatures + restrictions;
        assert!(
            stat_rows <= allowance && keyword_rows <= allowance,
            "{creatures} contributors, {restrictions} opposing restrictions: {stat_rows} additive stat and {keyword_rows} keyword provider rows"
        );
    }
}

#[test]
fn crew_retains_both_contributions_from_an_overlapping_static_source() {
    const BOOST: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[
            StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Modify,
                fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                    filters: &[CreatureFilter::YOURS],
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                }],
            },
            StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Ability,
                fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                    CreatureFilter::YOURS,
                    Keywords::CREW_VEHICLES_PLUS_TWO,
                ))],
            },
            StaticAbilityGroup {
                line: 2,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::SpellCastLimit(1)],
            },
        ],
        ..CardRules::EMPTY
    };
    let actor = Player::P0;
    let mut game = scenario(actor);
    let vehicle = named("Irontread Crusher");
    let boost = named("Rule of Law");
    let _rules = fixture_rules::activate(&[(vehicle, &VEHICLE), (boost, &BOOST)]);
    let vehicle = spawn(&mut game, actor, vehicle, Zone::Battlefield);
    spawn(&mut game, actor, boost, Zone::Battlefield);
    let pilot = put(&mut game, actor, "Ornithopter", Zone::Battlefield);
    let object = game.object_ref(pilot);
    act(&mut game, activate(vehicle, 0));
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    let receipt = game.state.stack.last().unwrap().crew.as_ref().unwrap();
    assert_eq!(receipt.contributors, [object]);
    assert_eq!(receipt.paid_power, Some(3));
}

#[test]
fn priority_crew_offers_share_contributors_across_animated_vehicle_sources() {
    let widths = [(8, 8), (32, 8), (8, 32), (32, 32)];
    let measurements = widths.map(|(vehicles, creatures)| {
        let actor = Player::P0;
        let mut game = scenario(actor);
        let airships: Vec<_> = (0..vehicles)
            .map(|_| put(&mut game, actor, "Phoenix Fleet Airship", Zone::Battlefield))
            .collect();
        for _ in 0..creatures {
            put(&mut game, actor, "Grizzly Bears", Zone::Battlefield);
        }
        Game::take_named_type_condition_rows();
        let offered = game.legal_actions();
        let work = Game::take_named_type_condition_rows();
        let missing = airships
            .iter()
            .filter(|&&source| !offered.contains(&activate(source, 0)))
            .count();
        (work, game.state.objects.len(), missing)
    });
    eprintln!(
        "Airship/Crew widths {widths:?}, named-type reads, arena sizes, and missing offers {measurements:?}"
    );
    for ((vehicles, creatures), (work, arena, missing)) in widths.into_iter().zip(measurements) {
        assert_eq!(missing, 0, "all {vehicles} Airships can offer Crew");
        assert!(
            (arena..=2 * arena).contains(&work),
            "{vehicles} Vehicle sources, {creatures} other creatures: {work} named-type reads"
        );
    }
}

#[test]
fn plain_priority_crew_excludes_its_source_and_preserves_activation_taxes() {
    let actor = Player::P0;
    let mut game = scenario(actor);
    let airships: Vec<_> = (0..8)
        .map(|_| put(&mut game, actor, "Phoenix Fleet Airship", Zone::Battlefield))
        .collect();
    game.tap_objects_as(actor, &airships[1..]);
    let source = airships[0];
    assert_ne!(game.object_view(source).kinds & CREATURE_KIND, 0);
    reject(&mut game, activate(source, 0));
    let other = put(&mut game, actor, "Irontread Crusher", Zone::Battlefield);
    let action = activate(other, 0);
    assert!(game.legal_actions().contains(&action));

    let mut taxed = game.clone();
    taxed.state.active = actor.other();
    taxed.state.players[actor.index()].mana = [0; 6];
    put(&mut taxed, actor.other(), "Tithe Taker", Zone::Battlefield);
    reject(&mut taxed, action.clone());

    act(&mut game, action);
    let object = game.object_ref(source);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    let crew = game.state.stack.last().unwrap().crew.as_ref().unwrap();
    assert_eq!(crew.contributors, [object]);
    assert_eq!(crew.paid_power, Some(4));
}

fn peacekeeper_names_for_crew(chosen: &str) -> Game {
    let actor = Player::P0;
    let mut game = scenario(actor.other());
    let peacekeeper = put(&mut game, actor.other(), "Anointed Peacekeeper", Zone::Hand);
    cast(&mut game, peacekeeper, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(rustmage::CardName::from_name(chosen).unwrap()),
        },
    );
    assert!(game.on_battlefield(peacekeeper));
    game.state.active = actor;
    game.state.priority = actor;
    game.state.players[actor.index()].mana = [0; 6];
    game
}

#[test]
fn unrelated_named_activation_tax_does_not_build_funding_for_each_unpayable_crew() {
    use rustmage_core::engine::funding::TEST_CREW_FUNDING_ROWS;
    let actor = Player::P0;
    let widths = [(8, 8), (32, 8), (8, 32), (32, 32)];
    let observations = widths.map(|(vehicles, creatures)| {
        let mut game = peacekeeper_names_for_crew("Lightning Bolt");
        let sources: Vec<_> = (0..vehicles)
            .map(|_| put(&mut game, actor, "Irontread Crusher", Zone::Battlefield))
            .collect();
        for _ in 0..creatures {
            put(&mut game, actor, "Ornithopter", Zone::Battlefield);
        }
        TEST_CREW_FUNDING_ROWS.set(0);
        let actions = game.legal_actions();
        let rows = TEST_CREW_FUNDING_ROWS.replace(0);
        assert!(actions.contains(&Action::Pass));
        assert!(
            sources
                .iter()
                .all(|&source| !actions.contains(&activate(source, 0)))
        );
        (rows, game.state.objects.len())
    });
    eprintln!(
        "zero-offer Vehicle and Ornithopter widths {widths:?}, funding and arena rows {observations:?}"
    );
    for ((vehicles, creatures), (rows, arena)) in widths.into_iter().zip(observations) {
        assert!(
            rows <= arena,
            "{vehicles} Vehicles and {creatures} Ornithopters built {rows} funding rows"
        );
    }
}

#[test]
fn a_named_activation_tax_still_applies_to_the_exact_crew_payment() {
    let actor = Player::P0;
    let mut game = peacekeeper_names_for_crew("Irontread Crusher");
    let source = put(&mut game, actor, "Irontread Crusher", Zone::Battlefield);
    let pilot = put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    let action = activate(source, 0);
    game.state.players[actor.index()].mana[5] = 1;
    reject(&mut game, action.clone());
    game.state.players[actor.index()].mana[5] = 2;
    act(&mut game, action);
    let object = game.object_ref(pilot);
    for _ in 0..4 {
        if game
            .state
            .stack
            .last()
            .is_some_and(|item| item.crew.is_some())
        {
            break;
        }
        let actions = game.legal_actions();
        if actions.contains(&Action::ChooseCrewer { object }) {
            act(&mut game, Action::ChooseCrewer { object });
        } else if actions.contains(&Action::FinishCrew) {
            act(&mut game, Action::FinishCrew);
        } else {
            assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
            pay(&mut game);
        }
    }
    let crew = game.state.stack.last().unwrap().crew.as_ref().unwrap();
    assert_eq!(crew.contributors, [object]);
    assert_eq!(game.state.players[actor.index()].mana[5], 0);
}
