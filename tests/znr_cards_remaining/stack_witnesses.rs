//! Actual Zendikar hand activations, copy destinations, and departure power.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(target: Target) -> Action {
    Action::ChooseTarget { target }
}

fn advance(game: &mut Game, step: Step) {
    for _ in 0..30 {
        if game.state.step == step {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach {step:?}");
}

fn deal(game: &mut Game, source: CardId, target: Target, combat: bool) {
    let source = game.damage_source(source);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target,
        amount: 2,
        combat,
        preventable: true,
    }]);
    game.prepare_triggers();
}

fn replay(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let actor = game.actor().unwrap();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|choice| *choice == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(actor, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn zagras_prices_distinct_party_members_and_destroys_the_exact_combat_hit_walker() {
    let p = Player::P0;
    let mut game = scenario(p);
    let zagras = put(&mut game, p, "Zagras, Thief of Heartbeats", Zone::Hand);
    let attacker = put(&mut game, p, "Expedition Champion", Zone::Battlefield);
    let mage = put(&mut game, p, "Magmatic Channeler", Zone::Battlefield);
    put(&mut game, p, "Murasa Brute", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        p.other(),
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    act(&mut game, Action::AnnounceCast { card: zagras });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    assert!(
        game.keywords(zagras).contains(
            Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::HASTE)
        )
    );
    for card in [attacker, mage] {
        assert!(game.keywords(card).contains(Keywords::DEATHTOUCH));
    }
    assert!(!game.keywords(enemy).contains(Keywords::DEATHTOUCH));
    let mut noncombat = game.clone();
    deal(&mut noncombat, attacker, Target::Card(walker), false);
    assert!(noncombat.state.stack.is_empty());
    assert_eq!(noncombat.counter_count(walker, CounterKind::Loyalty), 4);

    deal(&mut game, attacker, Target::Card(walker), true);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let mut changed = game.clone();
    changed.move_object(walker, Zone::Exile);
    changed.move_object(walker, Zone::Battlefield);
    changed.add_counter(walker, CounterKind::Loyalty, 2);
    settle(&mut changed);
    assert!(changed.on_battlefield(walker));
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
}

#[test]
fn zareth_san_returns_an_unblocked_rogue_and_enters_attacking_a_chosen_defender() {
    let p = Player::P1;
    let mut game = scenario(p);
    let zareth = put(&mut game, p, "Zareth San, the Trickster", Zone::Hand);
    let unblocked = put(
        &mut game,
        p.other(),
        "Grotag Night-Runner",
        Zone::Battlefield,
    );
    game.record_control(game.object_ref(unblocked), p, None);
    game.state.objects[unblocked as usize].summoning_sick = false;
    let blocked = put(&mut game, p, "Grotag Night-Runner", Zone::Battlefield);
    let wrong_type = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        p.other(),
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    reject(&mut game, activate(zareth, 0));
    advance(&mut game, Step::Attackers);
    for card in [unblocked, blocked, wrong_type] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, Step::Blockers);
    act(
        &mut game,
        Action::Block {
            attacker: blocked,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    game.state.players[p.index()].mana = [0, 1, 1, 0, 0, 2];

    let zareth_hand = game.object_ref(zareth);
    assert!(!game.observe(p.other()).known_hand.contains(&zareth_hand));
    replay(&mut game, activate(zareth, 0));
    assert!(game.observe(p.other()).known_hand.contains(&zareth_hand));
    for card in [blocked, wrong_type] {
        let invalid = Action::ChooseAdditionalCost {
            object: game.object_ref(card),
        };
        reject(&mut game, invalid);
    }
    let returned = Action::ChooseAdditionalCost {
        object: game.object_ref(unblocked),
    };
    act(&mut game, returned);
    pay(&mut game);
    assert_eq!(game.object_view(unblocked).zone, Zone::Hand);
    assert_eq!(game.object_view(unblocked).owner, p.other());
    pass_pair(&mut game);
    let defender = CombatDefender::Planeswalker(game.object_ref(walker));
    replay(&mut game, Action::ChooseEntryAttackingDefender { defender });
    assert!(game.keywords(zareth).contains(Keywords::FLASH));
    assert!(game.object_view(zareth).tapped);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|entry| entry.card == zareth && entry.defender == Some(defender))
    );
    assert!(
        !game
            .state
            .attacked_this_turn
            .contains(&game.object_ref(zareth))
    );
}

#[test]
fn zareth_san_uses_an_exact_permanent_card_in_the_damaged_players_graveyard() {
    let p = Player::P1;
    let mut game = scenario(p);
    let zareth = put(&mut game, p, "Zareth San, the Trickster", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    let own_land = put(&mut game, p, "Forest", Zone::Graveyard);
    let nonpermanent = put(&mut game, p.other(), "Opt", Zone::Graveyard);

    let mut noncombat = game.clone();
    deal(&mut noncombat, zareth, Target::Player(p.other()), false);
    assert!(noncombat.state.stack.is_empty());
    // A creature card remains a legal target, but the prohibited entry
    // cannot be offered as a choice during resolution (CR 608.2d).
    let mut blocked = game.clone();
    let creature = put(&mut blocked, p.other(), "Grizzly Bears", Zone::Graveyard);
    put(&mut blocked, p, "Grafdigger's Cage", Zone::Battlefield);
    deal(&mut blocked, zareth, Target::Player(p.other()), true);
    act(&mut blocked, target(Target::Card(creature)));
    pass_pair(&mut blocked);
    assert_eq!(blocked.state.pending, Pending::Priority);
    assert_eq!(blocked.object_view(creature).zone, Zone::Graveyard);

    deal(&mut game, zareth, Target::Player(p.other()), true);
    reject(&mut game, target(Target::Card(own_land)));
    reject(&mut game, target(Target::Card(nonpermanent)));
    act(&mut game, target(Target::Card(land)));

    let mut changed = game.clone();
    changed.move_object(land, Zone::Exile);
    changed.move_object(land, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(land).zone, Zone::Graveyard);

    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(land).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.on_battlefield(land));
    assert_eq!(game.object_view(land).controller, p);
    assert_eq!(game.object_view(land).owner, p.other());
}

#[test]
fn lithoform_engine_copies_only_its_controllers_ability_and_can_change_the_copy_target() {
    let p = Player::P0;
    let mut game = scenario(p);
    let engine = put(&mut game, p, "Lithoform Engine", Zone::Battlefield);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let dauntless = put(&mut game, p, "Dauntless Survivor", Zone::Hand);
    cast(&mut game, dauntless, None);
    pass_pair(&mut game);
    act(&mut game, target(Target::Card(first)));
    let ability = game.state.stack.last().unwrap().id;
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(p.other())));

    act(&mut game, activate(engine, 0));
    reject(&mut game, target(Target::Spell(shock)));
    act(&mut game, target(Target::Stack(ability)));
    pay(&mut game);
    assert!(game.object_view(engine).tapped);
    pass_pair(&mut game);
    replay(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
}

#[test]
fn lithoform_engine_retargets_an_instant_but_a_permanent_spell_copy_keeps_kicker() {
    let p = Player::P1;
    let mut game = scenario(p);
    let engine = put(&mut game, p, "Lithoform Engine", Zone::Battlefield);
    let charger = put(&mut game, p, "Shatterskull Charger", Zone::Hand);
    let fire = put(&mut game, p, "Shock", Zone::Hand);
    let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: charger });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    let mut permanent = game.clone();
    cast(&mut game, fire, Some(Target::Card(creature)));
    act(&mut game, activate(engine, 1));
    reject(&mut game, target(Target::Spell(charger)));
    act(&mut game, target(Target::Spell(fire)));
    pay(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(p.other()),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 2);
    assert_eq!(
        game.observe(p).players[p.other().index()].life,
        STARTING_LIFE - 2
    );

    act(&mut permanent, activate(engine, 2));
    act(&mut permanent, target(Target::Spell(charger)));
    pay(&mut permanent);
    pass_pair(&mut permanent);
    assert_eq!(permanent.state.pending, Pending::Priority);
    assert!(permanent.state.stack.last().unwrap().is_copy);
    settle(&mut permanent);
    let token = permanent
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token() && o.name == "Shatterskull Charger" && o.zone == Zone::Battlefield)
        .unwrap();
    assert_eq!(token.controller, p);
    assert_eq!((token.power, token.toughness), (5, 4));
    assert_eq!(permanent.counter_count(token.id, CounterKind::PlusOne), 1);
    assert_eq!(
        permanent.state.players[p.index()].turn_facts.kicked_casts,
        1
    );
}

#[test]
fn myriad_construct_uses_paid_entry_and_its_live_or_last_power_when_targeted_by_a_spell() {
    let p = Player::P0;
    let mut game = scenario(p);
    let construct = put(&mut game, p, "Myriad Construct", Zone::Hand);
    let enemy_ability = put(&mut game, p.other(), "Hall Monitor", Zone::Battlefield);
    let spell = put(&mut game, p, "Giant Growth", Zone::Hand);
    put(&mut game, p, "Battlefield Forge", Zone::Battlefield);
    put(&mut game, p.other(), "Forest", Zone::Battlefield);
    put(&mut game, p.other(), "Battlefield Forge", Zone::Battlefield);
    put(&mut game, p.other(), "Evolving Wilds", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: construct });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(construct, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, construct), (6, 6));
    act(&mut game, Action::Pass);
    act(&mut game, activate(enemy_ability, 0));
    act(&mut game, target(Target::Card(construct)));
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(construct));

    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, spell, Some(Target::Card(construct)));
    game.add_counter(construct, CounterKind::PlusOne, 2);
    let mut already_gone = game.clone();
    already_gone.move_object(construct, Zone::Exile);
    for branch in [&mut game, &mut already_gone] {
        settle(branch);
        let tokens = branch
            .observe(p)
            .objects
            .into_iter()
            .filter(|object| {
                object.is_token()
                    && object.zone == Zone::Battlefield
                    && object.controller == p
                    && object.has_subtype("Construct")
            })
            .collect::<Vec<_>>();
        assert_eq!(tokens.len(), 8);
        assert!(tokens.iter().all(|token| {
            token.kinds & 17 == 17 && token.colors == 0 && token.power == 1 && token.toughness == 1
        }));
    }
    assert_eq!(game.object_view(construct).zone, Zone::Graveyard);
    assert_eq!(already_gone.object_view(construct).zone, Zone::Exile);
}
