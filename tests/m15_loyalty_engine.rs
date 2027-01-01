use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ADD_USE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddPlaneswalkerLoyaltyUseThisTurn],
    ),
    ..CardRules::EMPTY
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        1,
        TargetPlan::NONE,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
const CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    ..WALKER
};
const CHECK: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoPlaneswalkerLoyaltyActivatedThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::LoseLife(
            PlayerSet::Controller,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn use_once(game: &mut Game, id: CardId) {
    act(game, activation(id));
    pay(game);
    settle(game);
}

fn grant(game: &mut Game, p: Player) {
    let spell = put(game, p, "Opt", Zone::Hand);
    cast(game, spell, None);
    settle(game);
}

#[test]
fn granted_uses_accumulate_per_walker_and_follow_later_control_without_resetting_usage() {
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let _rules = fixture_rules::activate(&[
        (walker, &WALKER),
        (Card::from_name("Opt").unwrap(), &ADD_USE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = spawn(&mut game, p, walker, Zone::Battlefield);
    game.add_counter(first, CounterKind::Loyalty, 4);
    use_once(&mut game, first);
    reject(&mut game, activation(first));
    grant(&mut game, p);
    use_once(&mut game, first);
    reject(&mut game, activation(first));
    grant(&mut game, p);
    let mut fresh = game.clone();
    fresh.move_object(first, Zone::Exile);
    let late = spawn(&mut fresh, p.other(), walker, Zone::Battlefield);
    fresh.add_counter(late, CounterKind::Loyalty, 4);
    fresh.change_controller(fresh.object_ref(late), p);
    for _ in 0..3 {
        use_once(&mut fresh, late);
    }
    reject(&mut fresh, activation(late));
    assert_eq!(fresh.object_view(late).multiple_loyalty_uses, Some(3));
    use_once(&mut game, first);
    reject(&mut game, activation(first));
    let before = game.snapshot();
    put(&mut game, p, "Oath of Teferi", Zone::Battlefield);
    use_once(&mut game, first);
    reject(&mut game, activation(first));
    assert_eq!(game.object_view(first).multiple_loyalty_uses, Some(4));
    game.restore(&before).unwrap();
    reject(&mut game, activation(first));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.object_view(first).loyalty_activated_this_turn);
    assert_eq!(game.object_view(first).multiple_loyalty_uses, None);
    assert!(game.player_cast_grants_view(p.index()).is_none());
    assert!(!game.state.players[p.index()].planeswalker_loyalty_activated_this_turn);
}

#[test]
fn history_counts_committed_walker_activations_before_the_observer_arrives() {
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let observer = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[
        (walker, &WALKER),
        (Card::GrizzlyBears, &CREATURE),
        (observer, &CHECK),
    ]);
    let p = Player::P1;
    for source in [walker, Card::GrizzlyBears] {
        let mut game = scenario(p);
        let id = spawn(&mut game, p, source, Zone::Battlefield);
        game.add_counter(id, CounterKind::Loyalty, 4);
        act(&mut game, activation(id));
        assert!(!game.state.players[p.index()].planeswalker_loyalty_activated_this_turn);
        pay(&mut game);
        settle(&mut game);
        assert!(game.state.players[p.index()].loyalty_ability_activated_this_turn);
        assert_eq!(
            game.state.players[p.index()].planeswalker_loyalty_activated_this_turn,
            source == walker
        );
        game.move_object(id, Zone::Graveyard);
        spawn(&mut game, p, observer, Zone::Battlefield);
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            if source == walker { 21 } else { 19 }
        );
    }
}

#[test]
fn repeated_loyalty_history_charges_only_ordered_lookup_work() {
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    for n in [40, 171] {
        let mut g = scenario(Player::P0);
        let sources: Vec<_> = (0..n)
            .map(|_| {
                let id = spawn(&mut g, Player::P0, walker, Zone::Battlefield);
                let source = g.object_ref(id);
                for _ in 0..3 {
                    if g.state.objects[id as usize].loyalty_usage.record_use() {
                        g.record_repeated_loyalty_use(source);
                    }
                }
                source
            })
            .collect();
        Game::limit_next_legality_check(16 * n);
        g.check_work(|| {
            for &source in &sources {
                assert_eq!(g.repeated_loyalty_uses(source), 3);
            }
        })
        .expect("repeated uses must not scan the full history for every walker");
    }
}

#[test]
fn repeated_loyalty_counts_follow_exact_incarnations_and_split_at_checkpoint() {
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &WALKER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, walker, Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, 4);
    for _ in 0..65 {
        g.add_planeswalker_loyalty_use(p);
    }
    for _ in 0..3 {
        use_once(&mut g, id);
    }
    let checkpoint = g.snapshot();
    for _ in 3..66 {
        use_once(&mut g, id);
    }
    assert_eq!(g.object_view(id).multiple_loyalty_uses, Some(66));
    reject(&mut g, activation(id));
    g.restore(&checkpoint).unwrap();
    assert_eq!(g.object_view(id).multiple_loyalty_uses, Some(3));
    g.move_object(id, Zone::Exile);
    g.move_object(id, Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, 4);
    assert!(!g.object_view(id).loyalty_activated_this_turn);
    for _ in 0..4 {
        use_once(&mut g, id);
    }
    assert_eq!(g.object_view(id).multiple_loyalty_uses, Some(4));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.object_view(id).multiple_loyalty_uses, None);
}
