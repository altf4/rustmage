use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const ARTIFACT: SacrificeFilter = SacrificeFilter {
    kinds: 16,
    keywords: Keywords::NONE,
    nonland: false,
    source_only: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::TapAnyUntappedPermanents,
                    players: PlayerSet::Controller,
                    filter: ARTIFACT,
                    amount: 0,
                    optional_skip: None,
                },
                Instruction::ReflexiveWithTargetLimit {
                    ability: 2,
                    limit: AmountValue::MovedCount,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                nonland: false,
                other: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::DamageScaled(AmountValue::ReflexiveTargetLimit)],
        },
    ],
    ..CardRules::EMPTY
};

const EMBLEM: Card = Card::from_catalogue_id(5535);
const PING: CardRules = CardRules {
    effect: Effect::Emblem,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Emblem,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: ARTIFACT,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::Damage(1)],
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn saga_card() -> Card {
    Card::from_name("The Huntsman's Redemption").unwrap()
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn chapter_two(game: &mut Game, source: CardId) {
    assert_eq!(game.counter_count(source, CounterKind::Lore), 0);
    game.add_counter(source, CounterKind::Lore, 1);
    game.begin_step(Step::Main1);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.counter_count(source, CounterKind::Lore), 2);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    assert_eq!(game.state.stack[0].reflexive_target_limit, None);
    passes(game);
}

fn choose_object(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if matches!(game.state.pending, Pending::Targets { .. }) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn counted_taps_precede_new_targeting_and_damage_uses_the_departed_saga() {
    let _rules = fixture_rules::activate(&[(saga_card(), &SAGA)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let saga = spawn(&mut game, player, saga_card(), Zone::Battlefield);
    let saga_ref = game.object_ref(saga);
    let first = put(&mut game, player, "Gleaming Barrier", Zone::Battlefield);
    let second = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let tapped = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let enemy_artifact = put(&mut game, other, "Candy Trail", Zone::Battlefield);
    let victim = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    game.grant_keyword_effects(
        &[first],
        game.object_ref(first),
        Keywords::PROTECTION_EVERYTHING,
    );
    chapter_two(&mut game, saga);
    assert_eq!(game.state.pending, Pending::EffectChoice { player });
    assert!(game.state.stack.is_empty());
    for id in [tapped, enemy_artifact, victim] {
        let action = choose_object(&game, id);
        reject(&mut game, action);
    }
    for id in [first, second] {
        let action = choose_object(&game, id);
        act(&mut game, action);
        assert!(!game.object_view(id).tapped);
    }
    let duplicate = choose_object(&game, first);
    reject(&mut game, duplicate);
    let pending = game.snapshot();

    let mut only_one_actual = game.clone();
    only_one_actual.state.objects[second as usize].tapped = true;
    act(&mut only_one_actual, Action::FinishEffectChoice);
    choose_target(&mut only_one_actual, Target::Card(victim));
    assert_eq!(
        only_one_actual.state.stack[0].reflexive_target_limit,
        Some(1)
    );
    settle(&mut only_one_actual);
    assert_eq!(only_one_actual.object_view(victim).damage, 1);

    let finish = Action::FinishEffectChoice;
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == finish)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, finish);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&pending).unwrap();
    assert_eq!(indexed.snapshot(), pending);

    assert!(game.object_view(first).tapped && game.object_view(second).tapped);
    assert!(matches!(game.state.pending, Pending::Targets { .. }));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(other),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy_artifact),
        },
    );
    choose_target(&mut game, Target::Card(victim));
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, saga_ref);
    assert_eq!(packet.reflexive_target_limit, Some(2));

    let response = put(&mut game, player, "Disenchant", Zone::Hand);
    cast(&mut game, response, Some(Target::Card(saga)));
    passes(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    assert_eq!(game.object_view(victim).damage, 0);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 2);
}

#[test]
fn zero_selected_or_zero_eligible_still_requires_a_reflexive_target() {
    let _rules = fixture_rules::activate(&[(saga_card(), &SAGA)]);
    let player = Player::P1;
    for has_eligible_artifact in [false, true] {
        let mut game = scenario(player);
        let saga = spawn(&mut game, player, saga_card(), Zone::Battlefield);
        let walker = put(
            &mut game,
            player.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 3);
        if has_eligible_artifact {
            put(&mut game, player, "Candy Trail", Zone::Battlefield);
        }
        chapter_two(&mut game, saga);
        if has_eligible_artifact {
            act(&mut game, Action::FinishEffectChoice);
        }
        assert!(matches!(game.state.pending, Pending::Targets { .. }));
        choose_target(&mut game, Target::Card(walker));
        assert_eq!(game.state.stack[0].reflexive_target_limit, Some(0));
        settle(&mut game);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    }
}

#[test]
fn a_command_zone_emblem_taps_a_summoning_sick_artifact_after_targeting_separately() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &PING)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        game.state.active = other;
        game.create_emblem(player, EMBLEM);
        game.create_emblem(other, EMBLEM);
        let [ours, theirs] = std::array::from_fn(|index| {
            let owner = [player, other][index];
            game.observe(player)
                .objects
                .iter()
                .find(|o| o.zone == Zone::Command && o.owner == owner)
                .unwrap()
                .id
        });
        let activate = |card| Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let newborn = put(&mut game, player, "Gleaming Barrier", Zone::Hand);
        game.move_object(newborn, Zone::Battlefield);
        assert!(game.object_view(newborn).summoning_sick);
        assert!(!game.object_view(newborn).keywords.contains(Keywords::HASTE));
        game.grant_keyword_effects(
            &[newborn],
            game.object_ref(newborn),
            Keywords::PROTECTION_EVERYTHING,
        );
        let enemy_artifact = put(&mut game, other, "Candy Trail", Zone::Battlefield);
        let nonartifact = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let tapped = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        game.state.objects[tapped as usize].tapped = true;
        game.state.players[player.index()].mana = [0; 6];
        reject(&mut game, activate(theirs));

        act(&mut game, activate(ours));
        choose_target(&mut game, Target::Player(other));
        let payment = |game: &Game, id| Action::ChooseAdditionalCost {
            object: game.object_ref(id),
        };
        for id in [enemy_artifact, nonartifact, tapped, ours] {
            let action = payment(&game, id);
            reject(&mut game, action);
        }
        let checkpoint = game.snapshot();
        let tap = payment(&game, newborn);
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == tap)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, tap);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        assert!(!game.object_view(newborn).tapped);
        pay(&mut game);

        assert!(game.object_view(newborn).tapped);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.source.unwrap().id, ours);
        assert_eq!(packet.targets[0].target, Target::Player(other));
        settle(&mut game);
        assert_eq!(game.state.players[other.index()].life, 19);
        assert_eq!(game.object_view(ours).zone, Zone::Command);
    }
}
