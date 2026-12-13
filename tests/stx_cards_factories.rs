use crate::stx_cards_black_red::{
    activation, active_tokens, back, branch_choice, finish_targets, identity, pay_activation, until,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn creature_token(
    game: &Game,
    owner: Player,
    factory: u16,
    subtype: &str,
    colors: u8,
    body: (i128, i128),
    keywords: Keywords,
) -> CardId {
    let ids = active_tokens(game, owner, identity(factory));
    assert_eq!(ids.len(), 1);
    for seat in [owner, owner.other()] {
        let observed = game.observe(seat);
        let object = observed.objects.iter().find(|v| v.id == ids[0]).unwrap();
        assert_eq!(object.card, identity(factory));
        assert!(object.is_token() && object.has_subtype(subtype));
        assert_eq!(
            (object.owner, object.controller, object.zone),
            (owner, owner, Zone::Battlefield)
        );
        assert_eq!((object.power, object.toughness), body);
        assert_eq!(object.colors, colors);
        assert!(object.keywords.contains(keywords));
    }
    ids[0]
}

fn emblem(game: &Game, p: Player, card: u16) -> CardId {
    let mut ids = Vec::new();
    for viewer in [p, p.other()] {
        let observed = game.observe(viewer);
        let found: Vec<_> = observed
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Command && o.card == identity(card))
            .collect();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].controller, p);
        ids.push(found[0].id);
    }
    assert_eq!(ids[0], ids[1]);
    ids[0]
}

#[test]
fn the_exhibition_creates_one_of_each_college_mascot_and_a_planeswalker_replaces_an_opponents_permanent_with_its_elemental()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    let exhibition = spawn(&mut g, p, identity(8700), Zone::Hand);
    cast(&mut g, exhibition, None);
    settle(&mut g);
    let elemental = creature_token(&g, p, 8983, "Elemental", 10, (4, 4), Keywords::NONE);
    let inkling = creature_token(&g, p, 8984, "Inkling", 5, (2, 1), Keywords::FLYING);
    let spirit = creature_token(&g, p, 5472, "Spirit", 9, (3, 2), Keywords::NONE);
    assert!(
        [elemental, inkling, spirit]
            .iter()
            .all(|&id| !g.object_view(id).tapped)
    );
    let will = spawn(&mut g, p, identity(8859), Zone::Hand);
    back(&mut g, will, &[]);
    settle(&mut g);
    let enemy = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let stale = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.set_counters(will, Counters::of(CounterKind::Loyalty, 7));
    act(&mut g, activation(will, 2));
    for card in [spirit, enemy, stale] {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    finish_targets(&mut g);
    pay_activation(&mut g);
    g.move_object(stale, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    assert!(!g.on_battlefield(spirit));
    assert_eq!(active_tokens(&g, p, identity(8983)).len(), 2);
    creature_token(&g, p.other(), 8983, "Elemental", 10, (4, 4), Keywords::NONE);
}

#[test]
fn the_blood_avatar_spell_creates_a_hasty_token_with_an_independent_attack_trigger() {
    let p = Player::P1;
    let mut g = scenario(p);
    let parent = spawn(&mut g, p, identity(8845), Zone::Hand);
    act(&mut g, Action::AnnounceBack { card: parent });
    act(&mut g, Action::ChooseX { value: 0 });
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }));
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(parent).zone, Zone::Graveyard);
    let avatar = creature_token(&g, p, 8982, "Avatar", 12, (3, 6), Keywords::HASTE);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: avatar });
    act(&mut g, Action::FinishAttackers);
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().id, avatar);
    g.move_object(avatar, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn pest_life_comes_from_its_death_fractals_receive_real_counters_and_treasures_pay_any_color() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dragon = spawn(&mut g, p, identity(8872), Zone::Battlefield);
    assert!(g.object_view(dragon).has_subtype("Dragon"));
    g.begin_step(Step::Upkeep);
    g.give_priority();
    until(&mut g, |g| !active_tokens(g, p, identity(8985)).is_empty());
    let pest = creature_token(&g, p, 8985, "Pest", 20, (1, 1), Keywords::NONE);
    let kill = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(pest)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    let model = spawn(&mut g, p, identity(8873), Zone::Hand);
    g.state.step = Step::Main1;
    cast(&mut g, model, None);
    settle(&mut g);
    let fractal = creature_token(&g, p, 5347, "Fractal", 18, (1, 1), Keywords::NONE);
    assert_eq!(g.counter_count(fractal, CounterKind::PlusOne), 1);
    let boost = spawn(&mut g, p, identity(8810), Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(fractal)));
    settle(&mut g);
    let treasure = active_tokens(&g, p, identity(5302))[0];
    assert!(g.object_view(treasure).has_subtype("Treasure"));
    assert_eq!(g.object_view(treasure).colors, 0);
    for color in 0..5 {
        let mut branch = g.clone();
        branch.state.players[p.index()].mana = [0; 6];
        let mut desired = [0; 6];
        desired[color] = 1;
        let action=branch.legal_actions().into_iter().find(|a|matches!(a,Action::ActivateMana{card,production,..} if *card==treasure && (*production==[0;6] || *production==desired))).unwrap();
        branch_choice(&mut branch, action);
        if matches!(branch.state.pending, Pending::EffectMana { .. }) {
            act(
                &mut branch,
                Action::ChooseMana {
                    production: desired,
                },
            );
        }
        assert!(!branch.on_battlefield(treasure));
        assert!(branch.state.stack.is_empty());
        assert_eq!(branch.state.players[p.index()].mana, desired);
    }
}

#[test]
fn lukka_grants_a_public_emblem_that_uses_the_entering_lifelink_creature_as_damage_source_after_it_leaves()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = spawn(&mut g, p, identity(8853), Zone::Hand);
    back(&mut g, walker, &[]);
    settle(&mut g);
    reject(&mut g, activation(walker, 2));
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 7));
    act(&mut g, activation(walker, 2));
    pay_activation(&mut g);
    settle(&mut g);
    let source = emblem(&g, p, 8986);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    g.move_object(foreign, Zone::Battlefield);
    assert!(g.state.pending_triggers.is_empty());
    let entrant = spawn(&mut g, p, identity(8869), Zone::Hand);
    cast(&mut g, entrant, None);
    let target = Action::ChooseTarget {
        target: Target::Player(p.other()),
    };
    until(&mut g, |g| g.legal_actions().contains(&target));
    branch_choice(&mut g, target);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, source);
    g.add_counter(entrant, CounterKind::PlusOne, 3);
    let mut live = g.clone();
    live.add_counter(entrant, CounterKind::PlusOne, 1);
    settle(&mut live);
    assert_eq!(
        (
            live.state.players[p.index()].life,
            live.state.players[p.other().index()].life
        ),
        (25, 15)
    );
    g.move_object(entrant, Zone::Hand);
    settle(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (24, 16)
    );
}

#[test]
fn rowan_grants_a_public_emblem_that_can_copy_one_cast_spell_and_retarget_without_another_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let walker = spawn(&mut g, p, identity(8859), Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    reject(&mut g, activation(walker, 1));
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    act(&mut g, activation(walker, 1));
    pay_activation(&mut g);
    settle(&mut g);
    let source = emblem(&g, p, 8987);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, creature, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, source);
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::DeclineResolutionMana)
    });
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.state.players[p.other().index()].life, 18);
    let ordinal = g.observe(p).players[p.index()].spells_cast_this_turn;
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    until(&mut g, |g| g.observe(p).retarget.is_some());
    branch_choice(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(creature),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(
        g.observe(p).players[p.index()].spells_cast_this_turn,
        ordinal
    );
}
