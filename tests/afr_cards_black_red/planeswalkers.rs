use super::{
    combat::declare, finish_targets, order_triggers, pass_pair, pay_if_offered,
    replay_observed_choice, support::*, tokens,
};
use rustmage_core::{
    cards::{Card, CounterKind, Counters, Keywords},
    engine::*,
};

const LOLTH: Card = Card::from_catalogue_id(8533);
const ZARIEL: Card = Card::from_catalogue_id(8592);
const SPIDER: Card = Card::from_catalogue_id(8685);
const DEVIL: Card = Card::from_catalogue_id(7236);
const LOLTH_EMBLEM: Card = Card::from_catalogue_id(8690);
const ZARIEL_EMBLEM: Card = Card::from_catalogue_id(8692);

fn announce(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    replay_observed_choice(game, announce(card, ability));
    finish_targets(game);
    pay_if_offered(game);
}

fn walker(game: &mut Game, player: Player, identity: Card) -> CardId {
    let card = spawn(game, player, identity, Zone::Hand);
    cast(game, card, None);
    settle(game);
    assert_eq!(game.counter_count(card, CounterKind::Loyalty), 4);
    card
}

fn confirm_emblem(game: &Game, player: Player, emblem: Card) {
    for viewer in [player, player.other()] {
        let view = game.observe(viewer);
        let command: Vec<_> = view
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Command && o.card == emblem)
            .collect();
        assert_eq!(command.len(), 1);
        assert_eq!(command[0].controller, player);
    }
}

#[test]
fn lolths_loyalty_draw_and_spider_factory_use_the_correct_player_and_cost() {
    let player = Player::P1;
    let mut root = scenario(player);
    let lolth = walker(&mut root, player, LOLTH);
    let top = put(&mut root, player, "Mountain", Zone::Library);
    let mut draw = root.clone();
    activate(&mut draw, lolth, 0);
    settle(&mut draw);
    assert_eq!(draw.observe(player).players[player.index()].life, 19);
    assert_eq!(draw.object_view(top).zone, Zone::Hand);
    assert!(
        draw.observe(player.other())
            .objects
            .iter()
            .all(|o| o.id != top)
    );
    assert_eq!(draw.counter_count(lolth, CounterKind::Loyalty), 4);
    reject(&mut draw, announce(lolth, 1));

    activate(&mut root, lolth, 1);
    assert_eq!(root.counter_count(lolth, CounterKind::Loyalty), 1);
    settle(&mut root);
    let view = root.observe(player.other());
    let spiders = tokens(&view, player, SPIDER);
    assert_eq!(spiders.len(), 2);
    assert!(spiders.iter().all(|o| (o.power, o.toughness) == (2, 1)
        && o.keywords.contains(Keywords::MENACE.union(Keywords::REACH))));
    assert_eq!(view.players[player.index()].life, 20);
    let spider = spiders[0].id;
    let enemy = put(&mut root, player.other(), "Goblin Piker", Zone::Battlefield);
    let removal = put(&mut root, player, "Shock", Zone::Hand);
    for (target, loyalty) in [(enemy, 1), (spider, 2)] {
        let mut game = root.clone();
        cast(&mut game, removal, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.counter_count(lolth, CounterKind::Loyalty), loyalty);
        assert_eq!(
            tokens(&game.observe(player.other()), player, SPIDER).len(),
            if target == spider { 1 } else { 2 }
        );
    }
}

#[test]
fn four_friendly_deaths_can_pay_lolths_ultimate_and_its_emblem_counts_prior_life_loss() {
    let player = Player::P0;
    let enemy = player.other();
    let mut root = scenario(player);
    let lolth = walker(&mut root, player, LOLTH);
    reject(&mut root, announce(lolth, 2));
    for _ in 0..4 {
        put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    }
    put(&mut root, enemy, "Hill Giant", Zone::Battlefield);
    let sweep = put(&mut root, player, "Day of Judgment", Zone::Hand);
    cast(&mut root, sweep, None);
    pass_pair(&mut root);
    order_triggers(&mut root);
    settle(&mut root);
    assert_eq!(root.counter_count(lolth, CounterKind::Loyalty), 8);
    activate(&mut root, lolth, 2);
    settle(&mut root);
    assert_eq!(root.object_view(lolth).zone, Zone::Graveyard);
    confirm_emblem(&root, player, LOLTH_EMBLEM);
    let attackers = [Card::GrizzlyBears, Card::GoblinPiker]
        .map(|card| spawn(&mut root, player, card, Zone::Battlefield));
    for shocks in [0, 3] {
        let mut game = root.clone();
        for _ in 0..shocks {
            let shock = put(&mut game, player, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Player(enemy)));
            settle(&mut game);
        }
        declare(&mut game, &attackers);
        pass_pair(&mut game);
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        let view = game.observe(enemy);
        assert_eq!(view.players[enemy.index()].life, 16 - 2 * shocks);
        assert_eq!(view.stack.len(), usize::from(shocks == 0));
        settle(&mut game);
        assert_eq!(
            game.observe(enemy).players[enemy.index()].life,
            if shocks == 0 { 12 } else { 10 }
        );
    }
}

#[test]
fn zariels_first_two_loyalty_abilities_affect_its_current_team_or_create_a_devils_death_trigger() {
    let player = Player::P1;
    let enemy = player.other();
    let mut root = scenario(player);
    let zariel = walker(&mut root, player, ZARIEL);
    let ally = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut root, enemy, "Hill Giant", Zone::Battlefield);
    let mut pump = root.clone();
    activate(&mut pump, zariel, 0);
    assert_eq!(pump.counter_count(zariel, CounterKind::Loyalty), 5);
    settle(&mut pump);
    let late = put(&mut pump, player, "Goblin Piker", Zone::Hand);
    cast(&mut pump, late, None);
    settle(&mut pump);
    for (id, power, haste) in [(ally, 3, true), (late, 2, false), (rival, 3, false)] {
        let object = pump.object_view(id);
        assert_eq!(object.power, power);
        assert_eq!(object.keywords.contains(Keywords::HASTE), haste);
    }
    reject(&mut pump, announce(zariel, 1));

    activate(&mut root, zariel, 1);
    settle(&mut root);
    assert_eq!(root.counter_count(zariel, CounterKind::Loyalty), 4);
    let view = root.observe(enemy);
    let devils = tokens(&view, player, DEVIL);
    assert_eq!(devils.len(), 1);
    let devil = devils[0];
    assert_eq!((devil.power, devil.toughness), (1, 1));
    let removal = put(&mut root, player, "Shock", Zone::Hand);
    cast(&mut root, removal, Some(Target::Card(devil.id)));
    pass_pair(&mut root);
    for target in [Target::Player(enemy), Target::Card(rival)] {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseTarget { target });
        finish_targets(&mut game);
        settle(&mut game);
        let after = game.observe(enemy);
        assert!(tokens(&after, player, DEVIL).is_empty());
        assert_eq!(
            after.players[enemy.index()].life,
            if target == Target::Player(enemy) {
                19
            } else {
                20
            }
        );
        assert_eq!(
            game.object_view(rival).damage,
            if target == Target::Card(rival) { 1 } else { 0 }
        );
    }
}

#[test]
fn zariels_emblem_untaps_its_own_chosen_creature_and_adds_just_one_combat_on_its_controllers_turn()
{
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let zariel = walker(&mut game, player, ZARIEL);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy_creature = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    game.set_counters(zariel, Counters::of(CounterKind::Loyalty, 5));
    reject(&mut game, announce(zariel, 2));
    game.set_counters(zariel, Counters::of(CounterKind::Loyalty, 6));
    activate(&mut game, zariel, 2);
    settle(&mut game);
    assert_eq!(game.object_view(zariel).zone, Zone::Graveyard);
    confirm_emblem(&game, player, ZARIEL_EMBLEM);
    pass_pair(&mut game);
    assert_eq!(game.observe(player).step, Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..12 {
        if game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ChooseTarget { .. }))
        {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::Pass | Action::AssignDamage { .. })
        });
    }
    assert_eq!(game.observe(player).step, Step::EndCombat);
    assert!(game.object_view(attacker).tapped);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy_creature),
        },
    );
    replay_observed_choice(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    finish_targets(&mut game);
    settle(&mut game);
    assert!(!game.object_view(attacker).tapped);
    assert_eq!(game.observe(enemy).additional_combats, 1);
    pass_pair(&mut game);
    assert_eq!(game.observe(enemy).step, Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..24 {
        if game.observe(player).step == Step::Main2 {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishBlockers | Action::AssignDamage { .. }
            )
        });
    }
    let after = game.observe(enemy);
    assert_eq!(after.step, Step::Main2);
    assert_eq!(after.additional_combats, 0);
    assert_eq!(after.players[enemy.index()].life, 16);
    assert!(game.object_view(attacker).tapped);
}
