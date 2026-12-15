//! Controller cycling, discard batches, exact arrivals and split draw replacements.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CYCLE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Hand,
    guard: ActivationGuard::Always,
    cycling: true,
    cost: ActivationCost {
        generic: 1,
        discard: true,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
};
const CYCLE_CARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[CYCLE],
    ..CardRules::EMPTY
};
const RETURN: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::NONE,
        program: &[Instruction::ShuffleCycledSourceOrEnter {
            name: "Grizzly Bears",
            minimum: 4,
        }],
    }],
    ..CYCLE_CARD
};
const WATCH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Cycled {
            first_each_turn: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const EACH: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Cycled {
            first_each_turn: false,
        },
        ..WATCH.triggers[0]
    }],
    ..WATCH
};
const FIRST_DISCARD: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstDiscardEachTurn,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::DiscardEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};
const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DiscardHand(PlayerSet::Controller)],
    ),
    ..CardRules::EMPTY
};
const COUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::RememberCount(AmountValue::ControllerCyclingCardsInGraveyard),
            Instruction::DamageScaled(AmountValue::RememberedCount),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::HasCycling,
        })),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
const REPLACE: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        first_layer: AbilityLayer::Rule,
        line: 0,
        fragments: &[StaticAbilityFragment::ReplaceCyclingDrawWithSharedTypeCast],
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        first_layer: AbilityLayer::Rule,
        line: 0,
        fragments: &[StaticAbilityFragment::DoubleDraw],
    }],
    ..REPLACE
};

fn cycle(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
}
fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn branch(game: Game, action: Action) -> Game {
    let snapshot = game.snapshot();
    let actor = game.actor().unwrap();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    drop(game);
    act(&mut raw, action.clone());
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, action);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    raw
}

#[test]
fn first_cycle_is_per_player_and_turn_even_before_a_watcher_enters() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CYCLE_CARD),
        (Card::HillGiant, &WATCH),
        (Card::from_name("Bear Cub").unwrap(), &EACH),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        cycle(&mut g, card);
        settle(&mut g);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.move_object(card, Zone::Hand);
        cycle(&mut g, card);
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(g.state.players[p.index()].life, 21);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.state.players[p.other().index()].life, 20);
        settle(&mut g);
        let history = g.observe(p.other()).cycling_history;
        assert_eq!(history.len(), 1);
        assert_eq!(
            (history[0].player, history[0].name, history[0].count),
            (p, "Grizzly Bears", 2)
        );
        g.state.turn += 1;
        let new = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        // Avoid an unrelated choice between two simultaneous triggers.
        let each = g
            .state
            .objects
            .iter()
            .position(|o| o.card.name() == "Bear Cub")
            .unwrap();
        g.move_object(each as CardId, Zone::Exile);
        cycle(&mut g, new);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 22);
    }
}

#[test]
fn first_discard_group_draws_the_actual_batch_only_once_and_cycle_is_a_discard() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &FIRST_DISCARD),
        (Card::Shock, &DISCARD),
        (Card::GrizzlyBears, &CYCLE_CARD),
    ]);
    let p = Player::P0;
    for before in [false, true] {
        let mut g = scenario(p);
        if before {
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
        }
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let land = put(&mut g, p, "Island", Zone::Hand);
        let creature = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        cast(&mut g, spell, None);
        passes(&mut g);
        act(&mut g, Action::Discard { card: land });
        assert_eq!(g.state.players[0].cards_discarded_this_turn, 0);
        assert_eq!(g.object_view(land).zone, Zone::Hand);
        reject(&mut g, Action::Discard { card: land });
        g = branch(g, Action::Discard { card: creature });
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_discarded_this_turn, 2);
        assert!(g.observe(p).cycling_history.is_empty());
        let amount = if before { 2 } else { 0 };
        assert_eq!(g.state.players[0].cards_drawn_this_turn, amount);
        if !before {
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
        }
        let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        cycle(&mut g, card);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, amount + 1);
        g.finish_cleanup();
        g.state.active = p;
        g.state.priority = p;
        g.state.pending = Pending::Priority;
        g.state.step = Step::Main1;
        g.state.players[0].mana = [2; 6];
        g.move_object(card, Zone::Hand);
        cycle(&mut g, card);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    }
}

#[test]
fn cycling_uses_live_name_history_and_the_discarded_graveyard_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    for count in 1..=4 {
        let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        cycle(&mut g, card);
        assert_eq!(g.state.stack.len(), 2);
        assert_eq!(g.observe(p).cycling_history[0].count, count);
        let mut stale = g.clone();
        stale.move_object(card, Zone::Exile);
        stale.move_object(card, Zone::Graveyard);
        passes(&mut stale);
        assert_eq!(stale.object_view(card).zone, Zone::Graveyard);
        act(&mut g, Action::Pass);
        g = branch(g, Action::Pass);
        assert_eq!(
            g.object_view(card).zone,
            if count < 4 {
                Zone::Library
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(g.state.players[1].cards_drawn_this_turn, count - 1);
        settle(&mut g);
    }
}

#[test]
fn graveyard_selector_and_sampled_quantity_include_typecycling_once() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &COUNT),
        (Card::from_name("Quick Study").unwrap(), &RECOVER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let cycling = put(&mut g, p, "Locust Spray", Zone::Graveyard);
    let forest = put(&mut g, p, "Timberland Ancient", Zone::Graveyard);
    let unrelated = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    put(&mut g, p.other(), "Timberland Ancient", Zone::Graveyard);
    let recover = put(&mut g, p, "Quick Study", Zone::Hand);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    put(&mut g, p, "Jetmir's Garden", Zone::Graveyard);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (23, 17));
    act(&mut g, Action::AnnounceCast { card: recover });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(unrelated),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(cycling)
    }));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(forest),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(forest).zone, Zone::Hand);
}

#[test]
fn replacing_a_cycling_draw_owns_the_exile_batch_and_cast_then_resumes_split_draws() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CYCLE_CARD),
        (Card::HillGiant, &REPLACE),
        (Card::from_name("Bear Cub").unwrap(), &DOUBLE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let double = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let bottom_hit = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let hit = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let miss = put(&mut g, p, "Shock", Zone::Library);
    let cycle_card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cycle(&mut g, cycle_card);
    passes(&mut g);
    let source = g.object_ref(source);
    let double = g.object_ref(double);
    let choice = g.observe(p.other()).draw_replacement.unwrap();
    assert_eq!(choice.cycling_exile_sources, [(source, 1)]);
    assert_eq!(choice.doubling_sources, [double]);
    for viewer in [p, p.other()] {
        assert!(
            g.observe(viewer)
                .objects
                .iter()
                .all(|o| o.id != hit && o.id != miss)
        );
    }
    reject(&mut g, Action::ChooseCyclingDrawExile { source, kinds: 2 });
    let mut one = branch(
        g.clone(),
        Action::ChooseCyclingDrawExile { source, kinds: 1 },
    );
    assert_eq!(one.object_view(hit).zone, Zone::Exile);
    assert_eq!(one.object_view(miss).zone, Zone::Exile);
    assert_eq!(one.object_view(bottom_hit).zone, Zone::Library);
    one = branch(one, Action::FinishResolutionCasts);
    assert_eq!(one.object_view(hit).zone, Zone::Library);
    assert_eq!(one.object_view(miss).zone, Zone::Library);
    assert_eq!(one.top_library_card(p), Some(bottom_hit));
    assert_eq!(one.state.players[0].cards_drawn_this_turn, 0);
    let mut two = branch(g, Action::ChooseDrawReplacement { source: double });
    let cast = Action::CastExiledDuringResolution {
        object: two.object_ref(hit),
        face: CastFace::Normal,
    };
    two = branch(two, cast);
    if matches!(two.state.pending, Pending::PayCosts { .. }) {
        pay(&mut two);
    }
    act(&mut two, Action::FinishResolutionCasts);
    assert_eq!(two.object_view(bottom_hit).zone, Zone::Exile);
    assert_eq!(two.object_view(miss).zone, Zone::Library);
    assert_eq!(two.object_view(hit).zone, Zone::Stack);
    act(&mut two, Action::FinishResolutionCasts);
    settle(&mut two);
    assert_eq!(two.object_view(hit).zone, Zone::Battlefield);
    assert_eq!(two.object_view(bottom_hit).zone, Zone::Library);
    assert_eq!(two.state.players[0].cards_drawn_this_turn, 0);
}

#[test]
fn land_cycles_and_ordinary_draws_bypass_replacement_and_a_miss_restores_the_library() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CYCLE_CARD),
        (Card::HillGiant, &REPLACE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p, "Jetmir's Garden", Zone::Hand);
    cycle(&mut g, land);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cycle(&mut g, card);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[0].library.len(), 7);
    for viewer in [p, p.other()] {
        let reveals = g.observe(viewer).zone_reveals;
        assert_eq!(reveals.len(), 7);
        assert!(reveals.iter().all(|r| r.from == Zone::Library
            && r.owner == p
            && r.card == Card::from_name("Forest").unwrap()));
    }
    g.draw_many_interruptible(p, 1);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}
