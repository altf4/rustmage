//! An optional counter placement cost on a target is distinct from its reward.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LOCK: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::Tap,
            Instruction::IfSubjectCanReceiveCounters {
                subject: Subject::Targets,
                skip: 3,
            },
            Instruction::May { skip: 2 },
            Instruction::PaySubjectCounterPlacement {
                subject: Subject::Targets,
                player: PlayerSet::Controller,
                kind: CounterKind::Stun,
                amount: 1,
            },
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Stun,
                amount: 1,
            },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const NO_COUNTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, source: CardId, card: CardId) {
    let target = Target::Card(card);
    let action = Action::Activate {
        card: source,
        ability: 0,
        target: Some(target),
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    if game.legal_actions().contains(&action) {
        act(game, action);
    } else {
        choose(
            game,
            |action| matches!(action, Action::AnnounceActivate { card, ability: 0, .. } if *card == source),
        );
        act(game, Action::ChooseTarget { target });
        pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn repeated_target_counter_choices_resolve_separately_on_the_surviving_targets() {
    const PLACE_ONE: Instruction = Instruction::ChooseObjects {
        kind: EffectChoiceKind::CountersOnTarget {
            group: 0,
            kind: CounterKind::Stun,
            amount: 1,
        },
        players: PlayerSet::Controller,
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
        amount: 1,
        optional_skip: None,
    };
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            &[
                Instruction::Tap,
                PLACE_ONE,
                PLACE_ONE,
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[first as usize].tapped = true;
    let doublers = [(); 2].map(|()| put(&mut game, player, "Doubling Season", Zone::Battlefield));
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    announce(&mut game, spell, &[first, second].map(Target::Card));
    let on_first = Action::ChooseEffectObject {
        object: game.object_ref(first),
    };
    let on_second = Action::ChooseEffectObject {
        object: game.object_ref(second),
    };
    let effect_actions = |branch: &Game| {
        branch
            .legal_actions()
            .into_iter()
            .filter(|action| *action != Action::Concede)
            .collect::<Vec<_>>()
    };
    let order_replacement = |branch: &mut Game| {
        assert_eq!(branch.state.pending, Pending::Replacement { player });
        choose(branch, |action| {
            matches!(action,
            Action::ChooseReplacement { source, .. } if source.card == doublers[0])
        });
    };

    let mut partial = game.clone();
    partial.move_object(second, Zone::Exile);
    partial.move_object(second, Zone::Battlefield);
    pass_pair(&mut partial);
    for placed in [4, 8] {
        assert_eq!(
            effect_actions(&partial).as_slice(),
            std::slice::from_ref(&on_first)
        );
        act(&mut partial, on_first.clone());
        order_replacement(&mut partial);
        assert_eq!(partial.counter_count(first, CounterKind::Stun), placed);
    }
    assert!(!partial.object_view(second).tapped);
    assert_eq!(partial.counter_count(second, CounterKind::Stun), 0);
    assert_eq!(partial.state.players[player.index()].life, 21);

    let mut none = game.clone();
    none.move_object(first, Zone::Exile);
    none.move_object(second, Zone::Exile);
    settle(&mut none);
    assert_eq!(none.state.players[player.index()].life, 20);

    let mut no_targets = scenario(player);
    let untargeted = put(&mut no_targets, player, "Opt", Zone::Hand);
    announce(&mut no_targets, untargeted, &[]);
    settle(&mut no_targets);
    assert_eq!(no_targets.state.players[player.index()].life, 21);

    pass_pair(&mut game);
    assert!(game.object_view(second).tapped);
    assert_eq!(effect_actions(&game), [on_first.clone(), on_second.clone()]);
    act(&mut game, on_first.clone());
    assert_eq!(game.counter_count(first, CounterKind::Stun), 0);
    order_replacement(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::Stun), 4);
    assert_eq!(effect_actions(&game), [on_first.clone(), on_second.clone()]);
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == on_first)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, on_first);
    assert_eq!(game.snapshot(), indexed.snapshot());
    order_replacement(&mut indexed);
    assert_eq!(indexed.counter_count(first, CounterKind::Stun), 8);
    assert_eq!(indexed.counter_count(second, CounterKind::Stun), 0);

    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, on_second);
    order_replacement(&mut indexed);
    assert_eq!(indexed.counter_count(first, CounterKind::Stun), 4);
    assert_eq!(indexed.counter_count(second, CounterKind::Stun), 4);
    assert_eq!(indexed.state.players[player.index()].life, 21);
}

#[test]
fn a_stun_counter_cost_and_its_source_effect_use_separate_events() {
    let source = Card::from_name("Grizzly Bears").unwrap();
    let prohibition = Card::from_name("Authority of the Consuls").unwrap();
    let _rules = fixture_rules::activate(&[(source, &LOCK), (prohibition, &NO_COUNTERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let wall = spawn(&mut game, player, source, Zone::Battlefield);
    let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    activate(&mut game, wall, target);
    let mut gone = game.clone();
    pass_pair(&mut game);
    assert!(game.object_view(target).tapped);
    assert!(matches!(game.state.pending, Pending::EffectOptional { player: p, .. } if p == player));

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.counter_count(target, CounterKind::Stun), 0);
    assert_eq!(declined.counter_count(wall, CounterKind::Stun), 0);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.counter_count(target, CounterKind::Stun), 1);
    assert_eq!(game.counter_count(wall, CounterKind::Stun), 2);

    gone.move_object(wall, Zone::Exile);
    gone.move_object(wall, Zone::Battlefield);
    pass_pair(&mut gone);
    act(&mut gone, Action::ChooseOptional { accept: true });
    assert_eq!(gone.counter_count(target, CounterKind::Stun), 1);
    assert_eq!(gone.counter_count(wall, CounterKind::Stun), 0);

    let mut blocked = scenario(player);
    spawn(&mut blocked, player, prohibition, Zone::Battlefield);
    let wall = spawn(&mut blocked, player, source, Zone::Battlefield);
    let target = put(&mut blocked, player.other(), "Bear Cub", Zone::Battlefield);
    activate(&mut blocked, wall, target);
    pass_pair(&mut blocked);
    assert!(blocked.object_view(target).tapped);
    assert_eq!(blocked.state.pending, Pending::Priority);
    assert_eq!(blocked.counter_count(target, CounterKind::Stun), 0);
    assert_eq!(blocked.counter_count(wall, CounterKind::Stun), 0);
}
