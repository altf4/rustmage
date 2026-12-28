use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn discard_something(game: &mut Game) {
    choose(game, |action| matches!(action, Action::Discard { .. }));
}

fn pay_and_discard(game: &mut Game, card: CardId) {
    let exact = game.object_ref(card);
    for _ in 0..8 {
        if game.state.announcing.is_none() {
            return;
        }
        let actions = game.legal_actions();
        let selected = actions
            .iter()
            .find(|action| {
                matches!(action, Action::ChooseAdditionalCost { object } if *object == exact)
                    || matches!(action, Action::Discard { card: offered } if *offered == card)
            })
            .or_else(|| {
                actions
                    .iter()
                    .find(|action| matches!(action, Action::PayCosts { .. }))
            })
            .or_else(|| {
                actions.iter().find(|action| {
                    matches!(
                        action,
                        Action::FinishAdditionalCostGroup
                            | Action::BeginOrderedCosts
                            | Action::ChooseActivationCost { .. }
                    )
                })
            })
            .unwrap_or_else(|| panic!("joint cost has no useful choice: {actions:?}"));
        act(game, selected.clone());
    }
    panic!("joint cost did not commit");
}

#[test]
fn farm_targets_combat_and_market_draws_discards_and_exiles() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Farm // Market", Zone::Hand);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, P, "Island", Zone::Hand);
    let second = put(&mut game, P, "Plains", Zone::Hand);
    let split = |half| Action::AnnounceSplit {
        card: spell,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    assert_eq!(game.object_mana_value(spell), 6);
    reject(&mut game, split(SplitHalf::Right));
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 2];
    act(&mut game, split(SplitHalf::Left));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().card,
        named("Farm")
    );
    settle(&mut game);
    assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    reject(&mut game, split(SplitHalf::Right));

    game.begin_step(Step::Main2);
    game.give_priority();
    game.state.players[P.index()].mana = [1, 1, 0, 0, 0, 2];
    reject(&mut game, split(SplitHalf::Left));
    act(&mut game, split(SplitHalf::Right));
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().card,
        named("Market")
    );
    let draw_count = game.state.players[P.index()].cards_drawn_this_turn;
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[P.index()].cards_drawn_this_turn,
        draw_count + 2
    );
    assert!(
        !game
            .observe(P.other())
            .objects
            .iter()
            .any(|view| view.id == first)
    );
    act(&mut game, Action::Discard { card: first });
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: second });
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn eternalized_tokens_preserve_printed_types_and_keywords_without_mana_cost() {
    for (name, stats_expected, kinds, keyword) in [
        (
            "Adorned Pouncer",
            (1, 1),
            &["Cat"][..],
            Keywords::DOUBLE_STRIKE,
        ),
        (
            "Proven Combatant",
            (1, 1),
            &["Human", "Warrior"][..],
            Keywords::NONE,
        ),
        (
            "Steadfast Sentinel",
            (2, 3),
            &["Human", "Cleric"][..],
            Keywords::VIGILANCE,
        ),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(stats(&game, source), stats_expected);
        assert!(game.keywords(source).contains(keyword));
        game.move_object(source, Zone::Graveyard);
        let mut short = game.clone();
        short.state.players[P.index()].mana = [0; 6];
        reject(&mut short, activation(source, 0));
        act(&mut game, activation(source, 0));
        pay(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Exile);
        assert_eq!(game.controlled_token_ids(P).count(), 0);
        settle(&mut game);
        let token = game.controlled_token_ids(P).next().unwrap();
        let view = game.object_view(token);
        assert_eq!((view.power, view.toughness), (4, 4));
        assert_eq!(game.object_mana_value(token), 0);
        assert_eq!(view.colors, 1 << ChoiceColor::Black.index());
        assert!(view.has_subtype("Zombie") && view.keywords.contains(keyword));
        assert!(kinds.iter().all(|subtype| view.has_subtype(subtype)));
    }
}

#[test]
fn champion_and_sunscourge_use_live_or_departed_power_for_their_entry_effects() {
    let mut game = scenario(P);
    let champion = put(&mut game, P, "Champion of Wits", Zone::Hand);
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    put(&mut game, P, "Forest", Zone::Library);
    cast(&mut game, champion, None);
    pass_pair(&mut game);
    let mut decline = game.clone();
    pass_pair(&mut decline);
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
    cast(&mut game, growth, Some(Target::Card(champion)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 5);
    discard_something(&mut game);
    discard_something(&mut game);
    game.move_object(champion, Zone::Graveyard);
    act(&mut game, activation(champion, 0));
    pay(&mut game);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 9);
    discard_something(&mut game);
    discard_something(&mut game);

    let mut life = scenario(P);
    let source = put(&mut life, P, "Sunscourge Champion", Zone::Hand);
    let chosen = put(&mut life, P, "Island", Zone::Hand);
    let kill = put(&mut life, P, "Murder", Zone::Hand);
    cast(&mut life, source, None);
    pass_pair(&mut life);
    cast(&mut life, kill, Some(Target::Card(source)));
    settle(&mut life);
    assert_eq!(life.object_view(source).zone, Zone::Graveyard);
    assert_eq!(life.state.players[P.index()].life, 22);
    act(&mut life, activation(source, 0));
    pay_and_discard(&mut life, chosen);
    settle(&mut life);
    assert_eq!(life.object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(life.state.players[P.index()].life, 26);
}

#[test]
fn sinuous_striker_grows_then_pays_a_distinct_hand_card_to_eternalize() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Sinuous Striker", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    act(&mut game, activation(source, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 1));
    game.move_object(source, Zone::Graveyard);
    reject(&mut game, activation(source, 1));
    let paid = put(&mut game, P, "Island", Zone::Hand);
    act(&mut game, activation(source, 1));
    pay_and_discard(&mut game, paid);
    settle(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&game, token), (4, 4));
    assert!(game.object_view(token).has_subtype("Snake"));
    assert!(game.object_view(token).has_subtype("Warrior"));
    assert!(game.object_view(token).has_subtype("Zombie"));
    assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
}

#[test]
fn hour_exiles_two_exact_own_creatures_and_keeps_mana_costs_on_the_zombies() {
    let mut game = scenario(P);
    let hour = put(&mut game, P, "Hour of Eternity", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let food = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, P, "Island", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: hour });
    act(&mut game, Action::ChooseX { value: 2 });
    for id in [enemy, land] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in [bear, food] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 7);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for id in tokens {
        let object = game.object_view(id);
        assert!(object.has_subtype("Zombie"));
        assert!(!object.has_subtype("Bear") && !object.has_subtype("Golem"));
        assert_eq!(object.colors, 1 << ChoiceColor::Black.index());
        assert_eq!((object.power, object.toughness), (4, 4));
        assert_eq!(
            game.object_mana_value(id),
            if object.card == named("Gingerbrute") {
                1
            } else {
                2
            }
        );
    }
    for id in [bear, food] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn vizier_tutors_a_real_eternalize_creature_and_draws_before_its_token() {
    let mut game = scenario(P);
    let vizier = put(&mut game, P, "Vizier of the Anointed", Zone::Hand);
    let cat = put(&mut game, P, "Adorned Pouncer", Zone::Library);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let embalm = put(&mut game, P, "Sacred Cat", Zone::Graveyard);
    cast(&mut game, vizier, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: bear });
    act(&mut game, Action::ChooseSearch { card: cat });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(cat).zone, Zone::Graveyard);
    act(&mut game, activation(cat, 0));
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.controlled_token_ids(P).count(), 0);
    settle(&mut game);
    act(&mut game, activation(embalm, 0));
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.controlled_token_ids(P).count(), 1);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 2);
}

#[test]
fn saving_grace_flashes_redirects_and_keeps_its_last_host() {
    let mut game = scenario(P.other());
    game.state.priority = P;
    let aura = put(&mut game, P, "Saving Grace", Zone::Hand);
    let host = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let foreign = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, P.other(), "Shock", Zone::Hand);
    let removal = put(&mut game, P, "Naturalize", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, host), (5, 8));
    game.state.priority = P;
    cast(&mut game, removal, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(stats(&game, host), (5, 5));
    game.state.priority = P.other();
    cast(&mut game, shock, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(host).damage, 2);
}

#[test]
fn splendor_affects_only_its_enchanted_player_and_preserves_mana_and_loyalty() {
    let mut game = scenario(P);
    let aura = put(&mut game, P, "Overwhelming Splendor", Zone::Hand);
    let own = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let other = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
    let boots = put(&mut game, P, "Bonesplitter", Zone::Battlefield);
    let land = put(&mut game, P, "Island", Zone::Battlefield);
    let jace = put(&mut game, P, "Jace, Arcane Strategist", Zone::Battlefield);
    game.add_counter(jace, CounterKind::Loyalty, 4);
    cast(&mut game, aura, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(stats(&game, own), (1, 1));
    assert_eq!(stats(&game, other), (5, 5));
    assert!(!game.keywords(own).contains(Keywords::FLYING));
    reject(&mut game, activation(boots, 0));
    act(&mut game, Action::TapMana { card: land });
    act(&mut game, activation(jace, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 5);
    let serpent = put(&mut game, P, "Stonecoil Serpent", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: serpent });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(serpent, CounterKind::PlusOne), 0);
    assert_eq!(stats(&game, serpent), (1, 1));
}

#[test]
fn djeru_finds_a_walker_and_prevents_one_damage_per_hit() {
    let mut game = scenario(P);
    let djeru = put(&mut game, P, "Djeru, With Eyes Open", Zone::Hand);
    let walker = put(&mut game, P, "Jace, Arcane Strategist", Zone::Library);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, djeru, None);
    pass_pair(&mut game);
    assert!(game.keywords(djeru).contains(Keywords::VIGILANCE));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: bear });
    act(&mut game, Action::ChooseSearch { card: walker });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(walker).zone, Zone::Hand);
    assert!(
        game.observe(P.other())
            .objects
            .iter()
            .any(|view| view.id == walker)
    );
    cast(&mut game, walker, None);
    settle(&mut game);
    let loyalty = game.counter_count(walker, CounterKind::Loyalty);
    cast(&mut game, shock, Some(Target::Card(walker)));
    settle(&mut game);
    assert_eq!(
        game.counter_count(walker, CounterKind::Loyalty),
        loyalty - 1
    );
}

#[test]
fn sunmare_remembers_earlier_life_and_protects_only_other_horses() {
    let mut game = scenario(P);
    let lifegain = put(&mut game, P, "Aven of Enduring Hope", Zone::Hand);
    let mare = put(&mut game, P, "Crested Sunmare", Zone::Hand);
    let foreign = put(&mut game, P.other(), "Diamond Mare", Zone::Battlefield);
    cast(&mut game, lifegain, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    cast(&mut game, mare, None);
    settle(&mut game);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    let horse = game.controlled_token_ids(P).next().unwrap();
    let view = game.object_view(horse);
    assert_eq!((view.power, view.toughness, view.colors), (5, 5, 1));
    assert!(view.has_subtype("Horse") && view.keywords.contains(Keywords::INDESTRUCTIBLE));
    for id in [mare, foreign] {
        assert!(!game.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    game.move_object(mare, Zone::Graveyard);
    assert!(!game.keywords(horse).contains(Keywords::INDESTRUCTIBLE));
}
