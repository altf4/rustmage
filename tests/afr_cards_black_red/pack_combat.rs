use crate::{
    combat::declare, finish_targets, order_triggers, pass_pair, replay_observed_choice, support::*,
    tokens,
};
use rustmage_core::{
    cards::{Card, CounterKind, Counters, Keywords},
    engine::*,
    rng::Rng,
};

const BATTLE_CRY: Card = Card::from_catalogue_id(8552);
const DELINA: Card = Card::from_catalogue_id(8558);
const JAVELINEER: Card = Card::from_catalogue_id(8564);
const CAPTAIN: Card = Card::from_catalogue_id(8568);
const MINION: Card = Card::from_catalogue_id(8576);
const HUNTER: Card = Card::from_catalogue_id(8583);
const SINGER: Card = Card::from_catalogue_id(8585);
const GOBLIN: Card = Card::from_catalogue_id(5324);
const WIGHT: Card = Card::from_catalogue_id(8547);

fn finish_attack_triggers(game: &mut Game, defending: Player) {
    for _ in 0..32 {
        let view = game.observe(game.actor().unwrap());
        if game.state.pending == Pending::Priority
            && view.stack.is_empty()
            && view.resolving.is_none()
        {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::Pass)
                || *a
                    == Action::ChooseEntryAttackingDefender {
                        defender: CombatDefender::Player(defending),
                    }
        });
    }
    panic!("attack triggers did not resolve");
}

#[test]
fn valor_singers_target_changes_whether_both_declared_goblins_reach_six_power() {
    let player = Player::P0;
    let enemy = player.other();
    let mut root = scenario(player);
    let captain = spawn(&mut root, player, CAPTAIN, Zone::Battlefield);
    let goblin = spawn(&mut root, player, BATTLE_CRY, Zone::Battlefield);
    let singer = spawn(&mut root, player, SINGER, Zone::Battlefield);
    let rival = spawn(&mut root, enemy, CAPTAIN, Zone::Battlefield);
    pass_pair(&mut root);
    assert_eq!(root.observe(player).step, Step::BeginCombat);
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    for reaches_six in [false, true] {
        let mut game = root.clone();
        let target = if reaches_six { captain } else { singer };
        replay_observed_choice(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        finish_targets(&mut game);
        settle(&mut game);
        assert_eq!(
            game.object_view(captain).power,
            if reaches_six { 4 } else { 3 }
        );
        declare(&mut game, &[goblin, captain]);
        finish_attack_triggers(&mut game, enemy);
        let view = game.observe(enemy);
        let created = tokens(&view, player, GOBLIN);
        assert_eq!(created.len(), usize::from(reaches_six));
        assert_eq!(
            game.object_view(captain)
                .keywords
                .contains(Keywords::FIRST_STRIKE),
            reaches_six
        );
        if let Some(token) = created.first() {
            assert!(token.attacking && token.tapped);
            assert_eq!((token.power, token.toughness), (1, 1));
        }
        assert_eq!(game.declared_attackers_this_turn(player), 2);
    }
}

#[test]
fn battle_crys_paid_haste_and_power_belong_only_to_goblins_you_control() {
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, BATTLE_CRY, Zone::Battlefield);
    let fresh = spawn(&mut game, player, CAPTAIN, Zone::Hand);
    let outsider = spawn(&mut game, player, SINGER, Zone::Battlefield);
    let enemy = spawn(&mut game, player.other(), CAPTAIN, Zone::Battlefield);
    cast(&mut game, fresh, None);
    settle(&mut game);
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, activate.clone());
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut game, activate);
    pay(&mut game);
    settle(&mut game);
    for (id, power, haste) in [
        (source, 3, true),
        (fresh, 4, true),
        (outsider, 2, false),
        (enemy, 3, false),
    ] {
        let object = game.object_view(id);
        assert_eq!(object.power, power);
        assert_eq!(object.keywords.contains(Keywords::HASTE), haste);
    }
    declare(&mut game, &[fresh]);
    assert!(game.object_view(fresh).attacking);
}

#[test]
fn minions_dragon_choice_stays_private_and_the_selected_dragon_enters_attacking_its_chosen_defender()
 {
    const DRAGON: Card = Card::from_catalogue_id(8580);
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let minion = spawn(&mut game, player, MINION, Zone::Battlefield);
    let heavy = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(8561),
        Zone::Battlefield,
    );
    let dragon = spawn(&mut game, player, DRAGON, Zone::Hand);
    let nondragon = spawn(&mut game, player, CAPTAIN, Zone::Hand);
    let walker = put(
        &mut game,
        enemy,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    assert!(game.object_view(minion).keywords.contains(Keywords::MENACE));
    let mut below = game.clone();
    declare(&mut below, &[minion]);
    assert!(below.observe(player).stack.is_empty());
    declare(&mut game, &[minion, heavy]);
    pass_pair(&mut game);
    let not_dragon = game.object_ref(nondragon);
    reject(&mut game, Action::PutHandCreature { object: not_dragon });
    let hidden = game.observe(enemy);
    assert!(hidden.actions.is_empty());
    assert!(
        hidden
            .objects
            .iter()
            .all(|o| o.id != dragon && o.id != nondragon)
    );
    let mut decline = game.clone();
    replay_observed_choice(&mut decline, Action::DeclineHandEntry);
    assert_eq!(decline.object_view(dragon).zone, Zone::Hand);
    assert_eq!(decline.observe(enemy).players[enemy.index()].life, 20);
    let chosen = game.object_ref(dragon);
    replay_observed_choice(&mut game, Action::PutHandCreature { object: chosen });
    for defender in [
        CombatDefender::Planeswalker(game.object_ref(walker)),
        CombatDefender::Player(enemy),
    ] {
        let mut branch = game.clone();
        replay_observed_choice(&mut branch, Action::ChooseHandDefender { defender });
        settle(&mut branch);
        let entering = branch.object_view(dragon);
        assert!(entering.attacking && entering.tapped);
        assert!(
            branch
                .state
                .attackers
                .iter()
                .any(|a| a.card == dragon && a.defender == Some(defender))
        );
        assert_eq!(branch.declared_attackers_this_turn(player), 2);
        assert_eq!(branch.observe(enemy).players[enemy.index()].life, 16);
    }
}

#[test]
fn tiger_tribe_sacrifices_another_creature_before_selecting_the_damage_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hunter = spawn(&mut game, player, HUNTER, Zone::Battlefield);
    let helper = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let target = spawn(
        &mut game,
        player.other(),
        Card::from_catalogue_id(8561),
        Zone::Battlefield,
    );
    assert!(
        game.object_view(hunter)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    declare(&mut game, &[hunter, helper]);
    pass_pair(&mut game);
    let mut skip = game.clone();
    if game
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        act(&mut skip, Action::ChooseOptional { accept: false });
        act(&mut game, Action::ChooseOptional { accept: true });
    } else {
        act(&mut skip, Action::DeclineEffectPayment);
    }
    settle(&mut skip);
    assert_eq!(skip.object_view(helper).zone, Zone::Battlefield);
    assert_eq!(skip.object_view(target).damage, 0);
    for invalid in [hunter, target] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::Sacrifice { object });
    }
    let sacrifice = game.object_ref(helper);
    replay_observed_choice(&mut game, Action::Sacrifice { object: sacrifice });
    assert_eq!(game.object_view(helper).zone, Zone::Graveyard);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    replay_observed_choice(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    finish_targets(&mut game);
    assert_eq!(game.object_view(target).damage, 0);
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 3);
}

#[test]
fn a_blocked_javelineer_targets_only_its_blocker_and_wights_simultaneous_death_still_sees_its_victim()
 {
    const ZOMBIE: Card = Card::from_catalogue_id(5258);
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let attacker = spawn(&mut game, player, JAVELINEER, Zone::Hand);
    let wight = spawn(&mut game, enemy, WIGHT, Zone::Battlefield);
    let other = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    let skull = spawn(
        &mut game,
        enemy,
        Card::from_catalogue_id(8563),
        Zone::Battlefield,
    );
    cast(&mut game, attacker, None);
    settle(&mut game);
    assert!(
        game.object_view(attacker)
            .keywords
            .contains(Keywords::HASTE)
    );
    declare(&mut game, &[attacker]);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: skull,
            attacker,
        },
    );
    replay_observed_choice(
        &mut game,
        Action::Block {
            blocker: wight,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    replay_observed_choice(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wight),
        },
    );
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(wight).damage, 1);
    for _ in 0..20 {
        if game.object_view(attacker).zone == Zone::Exile {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::AssignDamage { .. } | Action::PutTrigger { .. }
            )
        });
    }
    assert_eq!(game.object_view(attacker).zone, Zone::Exile);
    assert_eq!(game.object_view(wight).zone, Zone::Graveyard);
    let view = game.observe(player);
    let created = tokens(&view, enemy, ZOMBIE);
    assert_eq!(created.len(), 1);
    assert!(created[0].tapped);
    assert_eq!((created[0].power, created[0].toughness), (2, 2));
}

#[test]
fn delinas_optional_reroll_makes_independently_attacking_nonlegendary_copies_that_leave_at_end_of_combat()
 {
    let player = Player::P0;
    let enemy = player.other();
    let mut root = scenario(player);
    let delina = spawn(&mut root, player, DELINA, Zone::Battlefield);
    let rival = spawn(&mut root, enemy, CAPTAIN, Zone::Battlefield);
    let walker = put(
        &mut root,
        enemy,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    root.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    let defend_walker = CombatDefender::Planeswalker(root.object_ref(walker));
    let defend_player = CombatDefender::Player(enemy);
    declare(&mut root, &[delina]);
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    replay_observed_choice(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(delina),
        },
    );
    finish_targets(&mut root);
    root.state.rng = Rng(0);
    pass_pair(&mut root);
    replay_observed_choice(
        &mut root,
        Action::ChooseEntryAttackingDefender {
            defender: defend_walker,
        },
    );
    assert_eq!(root.observe(enemy).last_dice_roll.unwrap().kept, [16]);
    for again in [false, true] {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseOptional { accept: again });
        if again {
            replay_observed_choice(
                &mut game,
                Action::ChooseEntryAttackingDefender {
                    defender: defend_player,
                },
            );
            assert_eq!(game.observe(enemy).last_dice_roll.unwrap().kept, [1]);
        }
        finish_attack_triggers(&mut game, enemy);
        let view = game.observe(enemy);
        let copies: Vec<_> = view
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .collect();
        assert_eq!(copies.len(), if again { 2 } else { 1 });
        for (copy, defender) in copies.iter().zip([defend_walker, defend_player]) {
            assert!(copy.tapped && copy.attacking && !copy.is_legendary());
            assert_eq!(copy.name, game.object_view(delina).name);
            assert_eq!((copy.power, copy.toughness), (3, 2));
            assert!(
                game.state
                    .attackers
                    .iter()
                    .any(|a| a.card == copy.id && a.defender == Some(defender))
            );
        }
        assert_eq!(game.declared_attackers_this_turn(player), 1);
        game.begin_step(Step::EndCombat);
        game.give_priority();
        game.prepare_triggers();
        order_triggers(&mut game);
        settle(&mut game);
        assert!(game.object_view(delina).is_legendary());
        assert_eq!(game.object_view(delina).zone, Zone::Battlefield);
        assert!(
            game.observe(enemy)
                .objects
                .iter()
                .all(|o| o.zone != Zone::Battlefield || !o.is_token())
        );
    }
}

#[test]
fn battle_cry_applies_to_an_unanimated_goblin_that_becomes_a_creature_later() {
    let player = Player::P1;
    let mut root = scenario(player);
    let goblin = spawn(&mut root, player, BATTLE_CRY, Zone::Battlefield);
    let core = put(&mut root, player, "Firdoch Core", Zone::Hand);
    cast(&mut root, core, None);
    settle(&mut root);
    assert!(!root.object_view(core).is_creature());
    assert!(root.has_subtype(core, "Goblin"));

    for buffed in [false, true] {
        let mut game = root.clone();
        if buffed {
            replay_observed_choice(
                &mut game,
                Action::AnnounceActivate {
                    card: goblin,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            pay(&mut game);
            settle(&mut game);
        }
        assert!(!game.object_view(core).is_creature());
        replay_observed_choice(
            &mut game,
            Action::AnnounceActivate {
                card: core,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        settle(&mut game);
        let seen = game.observe(player.other());
        let animated = seen.objects.iter().find(|o| o.id == core).unwrap();
        assert!(animated.is_creature());
        assert_eq!(
            (animated.power, animated.toughness),
            (4 + i128::from(buffed), 4)
        );
        assert_eq!(animated.keywords.contains(Keywords::HASTE), buffed);
        pass_pair(&mut game);
        pass_pair(&mut game);
        let attack = Action::Attack { card: core };
        assert_eq!(game.observe(player).actions.contains(&attack), buffed);
        if buffed {
            replay_observed_choice(&mut game, attack);
            replay_observed_choice(&mut game, Action::FinishAttackers);
            assert!(game.observe(player.other()).attackers.contains(&core));
        }
    }
}
