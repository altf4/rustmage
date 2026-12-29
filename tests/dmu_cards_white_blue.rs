//! Dominaria United white and blue cards through their compiled typed definitions.

use crate::support::*;
use rustmage::{Card, CardName};
use rustmage_core::{cards::*, engine::*};

fn resolve(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn cast_kicked(game: &mut Game, card: CardId, kick: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kick });
    pay(game);
}

fn soldier_count(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == Card::from_catalogue_id(5318))
        .count()
}

#[test]
fn karn_uses_all_loyalty_abilities_and_his_emblem_taps_the_powerstone() {
    let player = Player::P0;
    let opponent = player.other();
    let mut root = scenario(player);
    let karn = put(&mut root, player, "Karn, Living Legacy", Zone::Hand);
    cast(&mut root, karn, None);
    settle(&mut root);
    assert_eq!(root.counter_count(karn, CounterKind::Loyalty), 4);
    let mut plus = root.clone();
    act(&mut plus, announce_ability(karn, 0));
    pay_if_needed(&mut plus);
    settle(&mut plus);
    assert_eq!(plus.counter_count(karn, CounterKind::Loyalty), 5);
    let stone = plus.controlled_token_ids(player).next().unwrap();
    assert_eq!(plus.object_view(stone).card, Card::from_catalogue_id(6972));
    assert!(plus.object_view(stone).tapped);

    let mut minus = root.clone();
    let lower = put(&mut minus, player, "Forest", Zone::Library);
    let top = put(&mut minus, player, "Opt", Zone::Library);
    act(&mut minus, announce_ability(karn, 1));
    pay_if_needed(&mut minus);
    resolve(&mut minus);
    assert_eq!(minus.counter_count(karn, CounterKind::Loyalty), 3);
    let mut declined = minus.clone();
    act(&mut declined, Action::ChooseX { value: 0 });
    assert_eq!(declined.top_library_card(player), Some(top));
    act(&mut minus, Action::ChooseX { value: 2 });
    choose(&mut minus, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    assert!(minus.observe(opponent).library_selection.is_none());
    assert_eq!(
        minus
            .observe(player)
            .library_selection
            .unwrap()
            .candidates
            .len(),
        2
    );
    act(&mut minus, Action::SelectLibrary { card: lower });
    act(&mut minus, Action::FinishLibrarySelection);
    assert_eq!(minus.object_view(lower).zone, Zone::Hand);
    assert_eq!(minus.state.players[player.index()].library[0], top);

    root.add_counter(karn, CounterKind::Loyalty, 3);
    act(&mut root, announce_ability(karn, 2));
    pay_if_needed(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(karn).zone, Zone::Graveyard);
    let emblem = root
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Command && object.card == Card::from_catalogue_id(6983))
        .unwrap()
        .id;
    root.create_tokens(player, Card::from_catalogue_id(6972), 1, false);
    let stone = root.controlled_token_ids(player).next().unwrap();
    act(&mut root, announce_ability(emblem, 0));
    target(&mut root, Target::Player(opponent));
    let object = root.object_ref(stone);
    act(&mut root, Action::ChooseAdditionalCost { object });
    pay_if_needed(&mut root);
    settle(&mut root);
    assert!(root.object_view(stone).tapped);
    assert_eq!(root.state.players[opponent.index()].life, 19);
}

#[test]
fn peacekeeper_privately_looks_then_taxes_the_opponents_spell_and_both_activations() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let peacekeeper = put(&mut game, player, "Anointed Peacekeeper", Zone::Hand);
    let foe_spell = put(&mut game, opponent, "Candy Trail", Zone::Hand);
    let own_spell = put(&mut game, player, "Candy Trail", Zone::Hand);
    let own = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let foe = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
    cast(&mut game, peacekeeper, None);
    resolve(&mut game);
    let look = game
        .observe(player)
        .entry_value
        .unwrap()
        .opponent_hand
        .unwrap();
    assert_eq!(
        look.iter().map(|card| card.id).collect::<Vec<_>>(),
        [foe_spell]
    );
    assert!(
        game.observe(opponent)
            .entry_value
            .unwrap()
            .opponent_hand
            .is_none()
    );
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Candy Trail").unwrap()),
        },
    );
    assert!(game.keywords(peacekeeper).contains(Keywords::VIGILANCE));
    let mut own_cast = game.clone();
    own_cast.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    cast(&mut own_cast, own_spell, None);

    let mut opposing_cast = game.clone();
    opposing_cast.state.active = opponent;
    opposing_cast.state.priority = opponent;
    opposing_cast.state.players[opponent.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut opposing_cast, Action::AnnounceCast { card: foe_spell });
    opposing_cast.state.players[opponent.index()].mana[5] = 3;
    cast(&mut opposing_cast, foe_spell, None);

    for (actor, source) in [(player, own), (opponent, foe)] {
        let mut branch = game.clone();
        branch.state.priority = actor;
        branch.state.players[actor.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut branch, announce_ability(source, 0));
        branch.state.players[actor.index()].mana[5] = 4;
        act(&mut branch, announce_ability(source, 0));
        assert_eq!(branch.mana_payment_domain().unwrap().generic, 4);
    }
}

#[test]
fn archangel_kicker_payments_are_independent_and_damage_is_lifelink() {
    let player = Player::P0;
    let foe = player.other();
    for (slots, damage) in [(0, 0), (1, 2), (2, 2), (3, 4)] {
        let mut game = scenario(player);
        let angel = put(&mut game, player, "Archangel of Wrath", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: angel });
        act(&mut game, Action::ChooseKickerCosts { slots });
        pay(&mut game);
        resolve(&mut game);
        assert!(
            game.keywords(angel)
                .contains(Keywords::FLYING.union(Keywords::LIFELINK))
        );
        for _ in 0..6 {
            match &game.state.pending {
                Pending::OrderTriggers { .. } => choose(&mut game, |action| {
                    matches!(action, Action::PutTrigger { .. })
                }),
                Pending::Targets { .. } => target(&mut game, Target::Player(foe)),
                Pending::Priority => break,
                other => panic!("unexpected Archangel choice {other:?}"),
            }
        }
        assert_eq!(game.state.stack.len(), damage / 2);
        settle(&mut game);
        assert_eq!(game.state.players[foe.index()].life, 20 - damage as i128);
        assert_eq!(game.state.players[player.index()].life, 20 + damage as i128);
    }
}

#[test]
fn the_three_white_enlist_cards_tap_a_separate_creature() {
    let player = Player::P1;
    for (name, base_power, ability, soldiers) in [
        ("Argivian Cavalier", 2, Keywords::NONE, 1),
        ("Benalish Faithbonder", 1, Keywords::VIGILANCE, 0),
        ("Coalition Skyknight", 2, Keywords::FLYING, 0),
    ] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, name, Zone::Hand);
        let support = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        cast(&mut game, attacker, None);
        settle(&mut game);
        assert_eq!(soldier_count(&game, player), soldiers, "{name}");
        assert!(game.keywords(attacker).contains(ability));
        game.state.objects[attacker as usize].summoning_sick = false;
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        let contributor = Some(game.object_ref(support));
        act(&mut game, Action::ChooseEnlist { contributor });
        assert!(game.object_view(support).tapped);
        settle(&mut game);
        assert_eq!(game.object_view(attacker).power, base_power + 3, "{name}");
        assert_eq!(
            game.object_view(attacker).tapped,
            ability != Keywords::VIGILANCE
        );
    }
}

#[test]
fn phalanx_affinity_counts_only_controlled_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let soldier = put(&mut game, player, "Argivian Phalanx", Zone::Hand);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 3];
    reject(&mut game, Action::AnnounceCast { card: soldier });
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: soldier });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 3);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, soldier), (4, 4));
    assert!(game.keywords(soldier).contains(Keywords::VIGILANCE));
}

#[test]
fn artillery_blast_requires_a_tapped_creature_and_counts_live_domain() {
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Artillery Blast", Zone::Hand);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let ready = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let swamp = put(&mut game, player, "Swamp", Zone::Battlefield);
    put(&mut game, player, "Plains", Zone::Battlefield);
    put(&mut game, player, "Plains", Zone::Battlefield);
    game.state.objects[victim as usize].tapped = true;
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ready),
        },
    );
    target(&mut game, Target::Card(victim));
    pay(&mut game);
    game.move_object(swamp, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 2);
}

#[test]
fn sleeper_only_makes_both_players_choose_a_sacrifice_when_kicked() {
    let player = Player::P1;
    let mut root = scenario(player);
    let sleeper = put(&mut root, player, "Benalish Sleeper", Zone::Hand);
    let own = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut root, player.other(), "Bear Cub", Zone::Battlefield);
    let other_enemy = put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
    let mut no_kick = root.clone();
    cast_kicked(&mut no_kick, sleeper, false);
    settle(&mut no_kick);
    assert!(no_kick.on_battlefield(enemy));

    cast_kicked(&mut root, sleeper, true);
    resolve(&mut root);
    resolve(&mut root);
    let own = root.object_ref(own);
    let enemy = root.object_ref(enemy);
    act(&mut root, Action::Sacrifice { object: own });
    assert!(root.on_battlefield(own.card));
    act(&mut root, Action::Sacrifice { object: enemy });
    assert_eq!(root.object_view(own.card).zone, Zone::Graveyard);
    assert_eq!(root.object_view(enemy.card).zone, Zone::Graveyard);
    assert!(root.on_battlefield(other_enemy) && root.on_battlefield(sleeper));
}

#[test]
fn captains_call_supplies_three_soldiers_that_vanguard_pumps() {
    let player = Player::P0;
    let mut game = scenario(player);
    let call = put(&mut game, player, "Captain's Call", Zone::Hand);
    let vanguard = put(&mut game, player, "Charismatic Vanguard", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, call, None);
    settle(&mut game);
    assert_eq!(soldier_count(&game, player), 3);
    for id in game.controlled_token_ids(player) {
        assert_eq!(stats(&game, id), (1, 1));
        assert_eq!(game.object_view(id).colors, 1);
        assert!(game.has_subtype(id, "Soldier"));
    }
    act(&mut game, announce_ability(vanguard, 0));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 4);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, vanguard), (4, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(
        game.controlled_token_ids(player)
            .all(|id| stats(&game, id) == (2, 2))
    );
    game.finish_cleanup();
    assert!(
        game.controlled_token_ids(player)
            .all(|id| stats(&game, id) == (1, 1))
    );
}

#[test]
fn citizens_arrest_exiles_an_opposing_planeswalker_until_its_exact_source_leaves() {
    let player = Player::P1;
    let mut game = scenario(player);
    let arrest = put(&mut game, player, "Citizen's Arrest", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        player.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    cast(&mut game, arrest, None);
    resolve(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    target(&mut game, Target::Card(walker));
    let mut removed_first = game.clone();
    removed_first.move_object(arrest, Zone::Graveyard);
    settle(&mut removed_first);
    assert!(removed_first.on_battlefield(walker));

    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Exile);
    game.move_object(arrest, Zone::Graveyard);
    assert!(game.on_battlefield(walker));
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
}

#[test]
fn kicked_skyrider_flashes_in_during_an_opponents_attack_and_counts_both_attackers() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let skyrider = put(&mut game, defender, "Cleaving Skyrider", Zone::Hand);
    let attackers = [(); 2].map(|_| put(&mut game, attacker, "Bear Cub", Zone::Battlefield));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    let mut unkicked = game.clone();
    cast_kicked(&mut unkicked, skyrider, false);
    settle(&mut unkicked);
    assert_eq!(unkicked.state.players[attacker.index()].life, 20);

    cast_kicked(&mut game, skyrider, true);
    resolve(&mut game);
    target(&mut game, Target::Player(attacker));
    settle(&mut game);
    assert_eq!(game.state.players[attacker.index()].life, 18);
    assert!(
        game.keywords(skyrider)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
}

#[test]
fn drawbridge_pays_its_tap_cost_and_taps_the_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bridge = put(&mut game, player, "Clockwork Drawbridge", Zone::Hand);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, bridge, None);
    settle(&mut game);
    assert!(game.keywords(bridge).contains(Keywords::DEFENDER));
    reject(&mut game, announce_ability(bridge, 0));
    game.state.objects[bridge as usize].summoning_sick = false;
    act(&mut game, announce_ability(bridge, 0));
    target(&mut game, Target::Card(enemy));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    assert!(game.object_view(bridge).tapped);
    assert!(!game.object_view(enemy).tapped);
    settle(&mut game);
    assert!(game.object_view(enemy).tapped);
}

#[test]
fn danitha_attaches_from_both_zones_and_hides_the_hand_candidate() {
    let player = Player::P1;
    let mut game = scenario(player);
    let danitha = put(&mut game, player, "Danitha, Benalia's Hope", Zone::Hand);
    let aura = put(&mut game, player, "Ethereal Armor", Zone::Hand);
    let equipment = put(&mut game, player, "Short Bow", Zone::Graveyard);
    cast(&mut game, danitha, None);
    resolve(&mut game);
    let source = game.object_ref(danitha);
    assert!(
        game.keywords(danitha).contains(
            Keywords::FIRST_STRIKE
                .union(Keywords::VIGILANCE)
                .union(Keywords::LIFELINK)
        )
    );
    resolve(&mut game);
    let aura = game.object_ref(aura);
    let equipment = game.object_ref(equipment);
    assert_eq!(
        game.observe(player).effect_choice.unwrap().candidates,
        [aura, equipment]
    );
    assert_eq!(
        game.observe(player.other())
            .effect_choice
            .unwrap()
            .candidates,
        [equipment]
    );
    for object in [aura, equipment] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseEffectObject { object });
        assert_eq!(branch.object_view(object.card).attached_to, Some(source));
    }
}

#[test]
fn defiler_pays_two_life_for_white_and_creates_a_soldier_for_the_committed_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let defiler = put(&mut game, player, "Defiler of Faith", Zone::Battlefield);
    let creature = put(&mut game, player, "Clockwork Drawbridge", Zone::Hand);
    assert!(game.keywords(defiler).contains(Keywords::VIGILANCE));
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: creature });
    assert_eq!(
        game.observe(player).defiler_offer.unwrap().source.card,
        defiler
    );
    reject(&mut game, Action::ChooseDefiler { pay: false });
    act(&mut game, Action::ChooseDefiler { pay: true });
    for _ in 0..12 {
        if game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
    }
    assert_eq!(game.state.players[player.index()].life, 18);
    settle(&mut game);
    assert_eq!(soldier_count(&game, player), 1);
    assert!(game.on_battlefield(creature));
}

fn scry_to_top(game: &mut Game, player: Player, amount: usize) {
    let view = game.observe(player).library_choice.unwrap();
    assert!(!view.surveil);
    assert_eq!(view.remaining.len(), amount);
    assert!(game.observe(player.other()).library_choice.is_none());
    for _ in 0..amount {
        choose(game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
}

fn start_chapter(game: &mut Game, saga: CardId, chapter: u16) {
    cast(game, saga, None);
    resolve(game);
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(chapter),
        },
    );
}

#[test]
fn destroy_evil_only_destroys_the_chosen_kind_of_legal_target() {
    let player = Player::P0;
    let foe = player.other();
    let mut root = scenario(player);
    let evil = put(&mut root, player, "Destroy Evil", Zone::Hand);
    let big = put(&mut root, foe, "Serra Angel", Zone::Battlefield);
    let small = put(&mut root, foe, "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut root, player, "Ethereal Armor", Zone::Battlefield);
    root.state.objects[enchantment as usize].attached_to = Some(root.object_ref(big));
    assert_eq!(stats(&root, small), (3, 3));
    for (mode, victim, illegal) in [(0, big, small), (1, enchantment, big)] {
        let mut game = root.clone();
        act(&mut game, Action::AnnounceCast { card: evil });
        act(&mut game, Action::ChooseMode { mode });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(illegal),
            },
        );
        target(&mut game, Target::Card(victim));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn griffin_protector_grows_for_its_controllers_other_creatures() {
    let player = Player::P1;
    let mut game = scenario(player);
    let griffin = put(&mut game, player, "Griffin Protector", Zone::Hand);
    let call = put(&mut game, player, "Captain's Call", Zone::Hand);
    cast(&mut game, griffin, None);
    settle(&mut game);
    assert_eq!(stats(&game, griffin), (2, 3));
    assert!(game.keywords(griffin).contains(Keywords::FLYING));
    cast(&mut game, call, None);
    resolve(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    settle(&mut game);
    assert_eq!(stats(&game, griffin), (5, 6));
}

#[test]
fn guardian_discards_to_protect_and_enlist_has_its_own_scry_trigger() {
    let player = Player::P0;
    let mut root = scenario(player);
    let guardian = put(
        &mut root,
        player,
        "Guardian of New Benalia",
        Zone::Battlefield,
    );
    let discard = put(&mut root, player, "Forest", Zone::Hand);
    let keep = put(&mut root, player, "Opt", Zone::Hand);
    let contributor = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let mut protects = root.clone();
    act(&mut protects, announce_ability(guardian, 0));
    let object = protects.object_ref(discard);
    act(&mut protects, Action::ChooseAdditionalCost { object });
    pay(&mut protects);
    assert_eq!(protects.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(protects.object_view(keep).zone, Zone::Hand);
    assert!(!protects.object_view(guardian).tapped);
    settle(&mut protects);
    assert!(protects.object_view(guardian).tapped);
    assert!(
        protects
            .keywords(guardian)
            .contains(Keywords::INDESTRUCTIBLE)
    );

    root.state.step = Step::Attackers;
    root.state.pending = Pending::Attackers;
    act(&mut root, Action::Attack { card: guardian });
    act(&mut root, Action::FinishAttackers);
    let contributor = Some(root.object_ref(contributor));
    act(&mut root, Action::ChooseEnlist { contributor });
    assert_eq!(root.state.ordering_triggers.len(), 2);
    let power = root
        .state
        .ordering_triggers
        .iter()
        .find(|item| item.kind == StackKind::TriggeredAbility { ability: 0 })
        .unwrap()
        .id;
    act(&mut root, Action::PutTrigger { id: power });
    resolve(&mut root);
    scry_to_top(&mut root, player, 2);
    settle(&mut root);
    assert_eq!(stats(&root, guardian), (5, 2));
}

#[test]
fn heroic_charge_only_grants_trample_when_kicked() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let charge = put(&mut game, player, "Heroic Charge", Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        cast_kicked(&mut game, charge, kicked);
        settle(&mut game);
        assert_eq!(stats(&game, ally), (4, 3));
        assert_eq!(game.keywords(ally).contains(Keywords::TRAMPLE), kicked);
        assert_eq!(stats(&game, enemy), (2, 2));
        assert!(!game.keywords(enemy).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn join_forces_untaps_and_pumps_two_chosen_creatures() {
    let player = Player::P1;
    let mut game = scenario(player);
    let join = put(&mut game, player, "Join Forces", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for id in [ally, enemy, idle] {
        game.state.objects[id as usize].tapped = true;
    }
    announce(&mut game, join, &[Target::Card(ally), Target::Card(enemy)]);
    settle(&mut game);
    for id in [ally, enemy] {
        assert!(!game.object_view(id).tapped);
        assert_eq!(stats(&game, id), (4, 4));
    }
    assert!(game.object_view(idle).tapped);
    assert_eq!(stats(&game, idle), (2, 2));
}

#[test]
fn rootweaver_and_missionary_require_their_respective_kicks_and_own_targets() {
    let player = Player::P0;
    for (name, zone, ability) in [
        (
            "Juniper Order Rootweaver",
            Zone::Battlefield,
            Keywords::NONE,
        ),
        ("Phyrexian Missionary", Zone::Graveyard, Keywords::LIFELINK),
    ] {
        let mut root = scenario(player);
        let source = put(&mut root, player, name, Zone::Hand);
        let own = put(&mut root, player, "Bear Cub", zone);
        let other = put(&mut root, player.other(), "Bear Cub", zone);
        let mut no_kick = root.clone();
        cast_kicked(&mut no_kick, source, false);
        settle(&mut no_kick);
        assert_eq!(no_kick.object_view(own).zone, zone);
        assert_eq!(no_kick.counter_count(own, CounterKind::PlusOne), 0);

        cast_kicked(&mut root, source, true);
        resolve(&mut root);
        assert!(root.keywords(source).contains(ability));
        reject(
            &mut root,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        target(&mut root, Target::Card(own));
        settle(&mut root);
        if zone == Zone::Battlefield {
            assert_eq!(root.counter_count(own, CounterKind::PlusOne), 1);
        } else {
            assert_eq!(root.object_view(own).zone, Zone::Hand);
        }
    }
}

#[test]
fn dawns_light_increases_the_cavaliers_life_gain_and_can_pump_itself() {
    let player = Player::P1;
    let mut game = scenario(player);
    let knight = put(
        &mut game,
        player,
        "Knight of Dawn's Light",
        Zone::Battlefield,
    );
    let cavalier = put(&mut game, player, "Mesa Cavalier", Zone::Hand);
    assert!(game.keywords(knight).contains(Keywords::FIRST_STRIKE));
    cast(&mut game, cavalier, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert!(game.keywords(cavalier).contains(Keywords::FLYING));
    act(&mut game, announce_ability(knight, 0));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, knight), (3, 3));
    assert_eq!(stats(&game, cavalier), (2, 1));
}

#[test]
fn leyline_binding_flashes_in_with_domain_and_exiles_any_opposing_nonland() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    game.state.active = foe;
    game.state.step = Step::End;
    let binding = put(&mut game, player, "Leyline Binding", Zone::Hand);
    let enemy = put(&mut game, foe, "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, foe, "Forest", Zone::Battlefield);
    put(&mut game, player, "Plains", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Plains", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: binding });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 3);
    pay(&mut game);
    resolve(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Exile);
    game.move_object(binding, Zone::Graveyard);
    assert!(game.on_battlefield(enemy));
}

#[test]
fn love_song_read_ahead_can_start_at_each_chapter() {
    let player = Player::P1;
    let foe = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let song = put(&mut game, player, "Love Song of Night and Day", Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
        start_chapter(&mut game, song, chapter);
        assert_eq!(
            game.counter_count(song, CounterKind::Lore),
            u64::from(chapter)
        );
        match chapter {
            1 => {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Player(player),
                    },
                );
                target(&mut game, Target::Player(foe));
            }
            3 => {
                for card in [ally, enemy] {
                    act(
                        &mut game,
                        Action::ChooseTarget {
                            target: Target::Card(card),
                        },
                    );
                }
                if game.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut game, Action::FinishTargets);
                }
            }
            _ => (),
        }
        settle(&mut game);
        assert_eq!(game.hand_count(player), if chapter == 1 { 2 } else { 0 });
        assert_eq!(game.hand_count(foe), if chapter == 1 { 2 } else { 0 });
        let birds: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(birds.len(), usize::from(chapter == 2));
        if let Some(&bird) = birds.first() {
            assert_eq!(game.object_view(bird).card, Card::from_catalogue_id(5237));
            assert!(game.keywords(bird).contains(Keywords::FLYING));
        }
        for id in [ally, enemy] {
            assert_eq!(
                game.counter_count(id, CounterKind::PlusOne),
                u64::from(chapter == 3)
            );
        }
        assert_eq!(
            game.object_view(song).zone,
            if chapter == 3 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn runic_shot_only_scries_on_a_kicked_spell_with_a_legal_tapped_target() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let shot = put(&mut game, player, "Runic Shot", Zone::Hand);
        let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let ready = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        game.state.objects[victim as usize].tapped = true;
        act(&mut game, Action::AnnounceCast { card: shot });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ready),
            },
        );
        target(&mut game, Target::Card(victim));
        pay(&mut game);
        resolve(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        if kicked {
            scry_to_top(&mut game, player, 2);
        } else {
            assert!(game.observe(player).library_choice.is_none());
        }
    }
}

#[test]
fn herbalist_gains_life_and_scries_when_attacking_taps_it() {
    let player = Player::P1;
    let mut game = scenario(player);
    let herbalist = put(&mut game, player, "Samite Herbalist", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: herbalist });
    act(&mut game, Action::FinishAttackers);
    assert!(game.object_view(herbalist).tapped);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    scry_to_top(&mut game, player, 1);
}

#[test]
fn paragon_shares_its_land_and_cast_use_and_the_grant_survives_its_departure() {
    let player = Player::P0;
    let mut root = scenario(player);
    let paragon = put(&mut root, player, "Serra Paragon", Zone::Battlefield);
    assert!(root.keywords(paragon).contains(Keywords::FLYING));
    let land = put(&mut root, player, "Evolving Wilds", Zone::Graveyard);
    let bear = put(&mut root, player, "Bear Cub", Zone::Graveyard);
    let expensive = put(&mut root, player, "Hill Giant", Zone::Graveyard);
    let source = root.object_ref(paragon);
    let play_kind = SourcePlayKind::FilteredGraveyardPlay;
    let cast_from = |card| Action::AnnounceSourceGraveyard {
        card,
        source,
        play_kind,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let play = Action::PlaySourceGraveyardLand {
        card: land,
        source,
        play_kind,
    };
    reject(&mut root, cast_from(expensive));
    let mut as_land = root.clone();
    act(&mut as_land, play.clone());
    reject(&mut as_land, cast_from(bear));
    as_land.move_object(paragon, Zone::Graveyard);
    act(&mut as_land, announce_ability(land, 0));
    pay_if_needed(&mut as_land);
    for _ in 0..8 {
        if as_land.object_view(land).zone == Zone::Exile {
            break;
        }
        act(&mut as_land, Action::Pass);
    }
    assert_eq!(as_land.object_view(land).zone, Zone::Exile);
    assert_eq!(as_land.state.players[player.index()].life, 22);

    act(&mut root, cast_from(bear));
    pay(&mut root);
    settle(&mut root);
    assert!(root.on_battlefield(bear));
    reject(&mut root, play);
    root.move_object(paragon, Zone::Graveyard);
    let destroy = put(&mut root, player, "Murder", Zone::Hand);
    cast(&mut root, destroy, Some(Target::Card(bear)));
    settle(&mut root);
    assert_eq!(root.object_view(bear).zone, Zone::Exile);
    assert_eq!(root.state.players[player.index()].life, 22);
}

#[test]
fn shalais_acolyte_enters_with_exactly_two_counters_only_when_kicked() {
    let player = Player::P1;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let angel = put(&mut game, player, "Shalai's Acolyte", Zone::Hand);
        cast_kicked(&mut game, angel, kicked);
        settle(&mut game);
        assert_eq!(
            game.counter_count(angel, CounterKind::PlusOne),
            if kicked { 2 } else { 0 }
        );
        assert!(game.keywords(angel).contains(Keywords::FLYING));
    }
}

#[test]
fn stall_for_time_taps_and_draws_even_without_its_optional_stun_counters() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let stall = put(&mut game, player, "Stall for Time", Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: stall });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        for card in [ally, enemy] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.hand_count(player), 1);
        for card in [ally, enemy] {
            assert!(game.object_view(card).tapped);
            assert_eq!(
                game.counter_count(card, CounterKind::Stun),
                u64::from(kicked)
            );
        }
    }
}

#[test]
fn temporary_lockdown_exiles_each_small_nonland_and_returns_exact_cards() {
    let player = Player::P1;
    let mut game = scenario(player);
    let lockdown = put(&mut game, player, "Temporary Lockdown", Zone::Hand);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    cast(&mut game, lockdown, None);
    settle(&mut game);
    for id in [own, enemy] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert!(game.on_battlefield(land) && game.on_battlefield(large));
    game.move_object(lockdown, Zone::Graveyard);
    for (id, controller) in [(own, player), (enemy, player.other())] {
        assert!(game.on_battlefield(id));
        assert_eq!(game.object_view(id).controller, controller);
    }
}

#[test]
fn urza_saga_scries_deploys_a_walker_and_grants_two_loyalty_activations() {
    let player = Player::P0;
    let mut root = scenario(player);
    let saga = put(&mut root, player, "Urza Assembles the Titans", Zone::Hand);
    let top_walker = put(
        &mut root,
        player,
        "Kaito, Cunning Infiltrator",
        Zone::Library,
    );
    let small_walker = put(&mut root, player, "Vraska, Betrayal's Sting", Zone::Hand);
    let large_walker = put(&mut root, player, "Ugin, Eye of the Storms", Zone::Hand);
    let karn = put(&mut root, player, "Karn, Living Legacy", Zone::Battlefield);
    root.add_counter(karn, CounterKind::Loyalty, 4);

    let mut first = root.clone();
    start_chapter(&mut first, saga, 1);
    resolve(&mut first);
    let look = first.observe(player).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 4);
    for object in look.remaining {
        act(
            &mut first,
            Action::ArrangeLibrary {
                card: object.id,
                destination: if object.id == top_walker {
                    LibraryDestination::Top
                } else {
                    LibraryDestination::Bottom
                },
            },
        );
    }
    assert!(first.observe(player.other()).last_library_reveal.is_none());
    act(&mut first, Action::ChooseOptional { accept: true });
    assert_eq!(first.object_view(top_walker).zone, Zone::Hand);
    assert!(first.observe(player.other()).last_library_reveal.is_some());
    assert_eq!(first.state.players[player.index()].cards_drawn_this_turn, 0);

    let mut second = root.clone();
    start_chapter(&mut second, saga, 2);
    resolve(&mut second);
    assert!(second.observe(player.other()).effect_choice.is_none());
    let object = second.object_ref(large_walker);
    reject(&mut second, Action::PutHandPermanent { object });
    let object = second.object_ref(small_walker);
    act(&mut second, Action::PutHandPermanent { object });
    assert!(second.on_battlefield(small_walker));

    start_chapter(&mut root, saga, 3);
    settle(&mut root);
    assert_eq!(root.object_view(saga).zone, Zone::Graveyard);
    for _ in 0..2 {
        act(&mut root, announce_ability(karn, 0));
        pay_if_needed(&mut root);
        settle(&mut root);
    }
    reject(&mut root, announce_ability(karn, 0));
    assert_eq!(root.counter_count(karn, CounterKind::Loyalty), 6);
}

#[test]
fn valiant_veteran_buffs_only_other_soldiers_and_exiles_itself_for_counters() {
    let player = Player::P1;
    let mut game = scenario(player);
    let veteran = put(&mut game, player, "Valiant Veteran", Zone::Battlefield);
    let soldier = put(&mut game, player, "Argivian Phalanx", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Argivian Phalanx",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, veteran), (2, 2));
    assert_eq!(stats(&game, soldier), (5, 5));
    assert_eq!(stats(&game, enemy), (4, 4));
    assert_eq!(stats(&game, ally), (2, 2));
    game.move_object(veteran, Zone::Graveyard);
    act(&mut game, announce_ability(veteran, 0));
    assert_eq!(
        game.mana_payment_domain().unwrap().required,
        [2, 0, 0, 0, 0, 0]
    );
    pay(&mut game);
    assert_eq!(game.object_view(veteran).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.counter_count(soldier, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 0);
}

#[test]
fn wingmantle_counts_its_own_defender_and_later_triggers_for_another() {
    let player = Player::P0;
    let mut game = scenario(player);
    let chaplain = put(&mut game, player, "Wingmantle Chaplain", Zone::Hand);
    let colony = put(&mut game, player, "Coral Colony", Zone::Hand);
    put(&mut game, player, "Clockwork Drawbridge", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Clockwork Drawbridge",
        Zone::Battlefield,
    );
    cast(&mut game, chaplain, None);
    settle(&mut game);
    assert!(game.keywords(chaplain).contains(Keywords::DEFENDER));
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    cast(&mut game, colony, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(player).count(), 3);
    assert!(
        game.controlled_token_ids(player)
            .all(|id| game.object_view(id).card == Card::from_catalogue_id(5237))
    );
}

#[test]
fn loremaster_gives_the_active_opponent_the_choice_and_the_tax_survives_departure() {
    let player = Player::P1;
    let active = player.other();
    let mut game = scenario(active);
    let loremaster = put(&mut game, player, "Academy Loremaster", Zone::Battlefield);
    let spell = put(&mut game, active, "Bear Cub", Zone::Hand);
    let forest = put(&mut game, active, "Forest", Zone::Battlefield);
    game.state.step = Step::Upkeep;
    resolve(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    resolve(&mut game);
    assert_eq!(game.actor(), Some(active));
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.hand_count(active), 2);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.hand_count(active), 3);
    game.move_object(loremaster, Zone::Graveyard);
    resolve(&mut game);
    assert_eq!(game.state.step, Step::Main1);
    for branch in [&mut decline, &mut game] {
        branch.state.step = Step::Main1;
        branch.state.players[active.index()].mana = [0, 0, 0, 0, 0, 1];
    }
    assert!(
        decline
            .legal_actions()
            .contains(&Action::AnnounceCast { card: spell })
    );
    reject(&mut game, Action::AnnounceCast { card: spell });
    let second = put(&mut game, active, "Forest", Zone::Battlefield);
    let third = put(&mut game, active, "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    for card in [forest, second, third] {
        act(&mut game, Action::TapMana { card });
    }
    assert_eq!(game.mana_payment_domain().unwrap().generic, 3);
}

#[test]
fn academy_wall_loots_only_once_each_turn_even_if_the_first_offer_is_declined() {
    let player = Player::P1;
    let foe = player.other();
    let mut root = scenario(player);
    let wall = put(&mut root, player, "Academy Wall", Zone::Battlefield);
    let first = put(&mut root, player, "Shock", Zone::Hand);
    let second = put(&mut root, player, "Shock", Zone::Hand);
    let discard = put(&mut root, player, "Forest", Zone::Hand);
    assert!(root.keywords(wall).contains(Keywords::DEFENDER));
    cast(&mut root, first, Some(Target::Player(foe)));
    resolve(&mut root);
    for accept in [false, true] {
        let mut game = root.clone();
        act(&mut game, Action::ChooseOptional { accept });
        if accept {
            act(&mut game, Action::Discard { card: discard });
            assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        }
        settle(&mut game);
        cast(&mut game, second, Some(Target::Player(foe)));
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
    }
}

#[test]
fn aether_channeler_chooses_each_of_its_three_distinct_modes() {
    let player = Player::P0;
    let mut root = scenario(player);
    let channeler = put(&mut root, player, "Aether Channeler", Zone::Hand);
    let rival = put(&mut root, player.other(), "Candy Trail", Zone::Battlefield);
    let land = put(&mut root, player.other(), "Forest", Zone::Battlefield);
    cast(&mut root, channeler, None);
    resolve(&mut root);
    for mode in 0..3 {
        let mut game = root.clone();
        act(&mut game, Action::ChooseMode { mode });
        if mode == 1 {
            for card in [channeler, land] {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(card),
                    },
                );
            }
            target(&mut game, Target::Card(rival));
        }
        settle(&mut game);
        assert_eq!(
            game.controlled_token_ids(player).count(),
            usize::from(mode == 0)
        );
        assert_eq!(
            game.object_view(rival).zone,
            if mode == 1 {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.hand_count(player), if mode == 2 { 1 } else { 0 });
    }
}

#[test]
fn battlewing_mystic_discards_its_old_hand_only_on_the_kicked_entry() {
    let player = Player::P1;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let mystic = put(&mut game, player, "Battlewing Mystic", Zone::Hand);
        let old = [(); 3].map(|_| put(&mut game, player, "Bear Cub", Zone::Hand));
        cast_kicked(&mut game, mystic, kicked);
        if kicked {
            resolve(&mut game);
            resolve(&mut game);
            for card in old {
                act(&mut game, Action::Discard { card });
            }
        }
        settle(&mut game);
        assert!(game.keywords(mystic).contains(Keywords::FLYING));
        assert_eq!(game.hand_count(player), if kicked { 2 } else { 3 });
        for card in old {
            assert_eq!(
                game.object_view(card).zone,
                if kicked { Zone::Graveyard } else { Zone::Hand }
            );
        }
    }
}

fn unblocked_damage_trigger(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    for _ in 0..20 {
        if !game.state.stack.is_empty() {
            return;
        }
        match game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::Blockers => act(game, Action::FinishBlockers),
            ref pending => panic!("unexpected combat choice {pending:?}"),
        }
    }
    panic!("combat damage trigger did not reach the stack");
}

#[test]
fn combat_research_draws_for_its_creature_and_grants_only_legends_stats_and_ward() {
    let player = Player::P0;
    let foe = player.other();
    for (name, legendary) in [("Bear Cub", false), ("Danitha, Benalia's Hope", true)] {
        let mut game = scenario(player);
        let aura = put(&mut game, player, "Combat Research", Zone::Hand);
        let creature = put(&mut game, player, name, Zone::Battlefield);
        cast(&mut game, aura, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(
            game.object_view(aura).attached_to,
            Some(game.object_ref(creature))
        );
        assert_eq!(
            stats(&game, creature),
            if legendary { (5, 5) } else { (2, 2) }
        );
        let mut response = game.clone();
        act(&mut response, Action::Pass);
        let removal = put(&mut response, foe, "Murder", Zone::Hand);
        cast(&mut response, removal, Some(Target::Card(creature)));
        assert_eq!(response.state.stack.len(), if legendary { 2 } else { 1 });
        if legendary {
            resolve(&mut response);
            assert_eq!(
                response
                    .observe(foe)
                    .resolution_payment
                    .unwrap()
                    .cost
                    .generic,
                1
            );
            act(&mut response, Action::DeclineResolutionMana);
            assert!(response.on_battlefield(creature));
        }
        unblocked_damage_trigger(&mut game, creature);
        settle(&mut game);
        assert_eq!(game.hand_count(player), 1);
    }
}

#[test]
fn coral_colony_mills_its_chosen_player_for_the_live_defender_count() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(player);
    let colony = put(&mut game, player, "Coral Colony", Zone::Battlefield);
    let other_defender = put(&mut game, player, "Clockwork Drawbridge", Zone::Battlefield);
    put(&mut game, foe, "Clockwork Drawbridge", Zone::Battlefield);
    act(&mut game, announce_ability(colony, 0));
    target(&mut game, Target::Player(foe));
    pay(&mut game);
    assert!(game.object_view(colony).tapped && game.keywords(colony).contains(Keywords::DEFENDER));
    game.move_object(other_defender, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[foe.index()].library.len(), 7);
    assert_eq!(game.state.players[player.index()].library.len(), 8);
}

#[test]
fn defiler_of_dreams_reduces_the_blue_symbol_and_draws_on_the_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let defiler = put(&mut game, player, "Defiler of Dreams", Zone::Battlefield);
    let wall = put(&mut game, player, "Academy Wall", Zone::Hand);
    assert!(game.keywords(defiler).contains(Keywords::FLYING));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, Action::AnnounceCast { card: wall });
    assert_eq!(
        game.observe(player).defiler_offer.unwrap().source.card,
        defiler
    );
    act(&mut game, Action::ChooseDefiler { pay: true });
    for _ in 0..12 {
        if game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
    }
    assert_eq!(game.state.players[player.index()].life, 18);
    resolve(&mut game);
    assert_eq!(game.hand_count(player), 1);
    assert_eq!(game.object_view(wall).zone, Zone::Stack);
    settle(&mut game);
}

#[test]
fn djinn_of_the_fountain_grows_blinks_or_scries_from_cast_modes() {
    let player = Player::P1;
    let foe = player.other();
    let mut root = scenario(player);
    let djinn = put(
        &mut root,
        player,
        "Djinn of the Fountain",
        Zone::Battlefield,
    );
    assert!(root.keywords(djinn).contains(Keywords::FLYING));
    let shock = put(&mut root, player, "Shock", Zone::Hand);
    cast(&mut root, shock, Some(Target::Player(foe)));
    let old = root.object_ref(djinn);
    for mode in 0..3 {
        let mut game = root.clone();
        act(&mut game, Action::ChooseMode { mode });
        resolve(&mut game);
        match mode {
            0 => assert_eq!(stats(&game, djinn), (5, 5)),
            1 => assert_eq!(game.object_view(djinn).zone, Zone::Exile),
            2 => scry_to_top(&mut game, player, 1),
            _ => unreachable!(),
        }
        settle(&mut game);
        if mode == 1 {
            game.state.step = Step::Main2;
            resolve(&mut game);
            settle(&mut game);
            assert!(game.on_battlefield(djinn));
            assert_eq!(game.object_view(djinn).controller, player);
            assert_ne!(game.object_ref(djinn), old);
        }
    }
}

#[test]
fn ertais_scorn_reduces_blue_after_the_opponents_second_cast() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(foe);
    let scorn = put(&mut game, player, "Ertai's Scorn", Zone::Hand);
    let first = put(&mut game, foe, "Shock", Zone::Hand);
    let second = put(&mut game, foe, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut game, first, Some(Target::Player(player)));
    let mut early = game.clone();
    act(&mut early, Action::Pass);
    reject(&mut early, Action::AnnounceCast { card: scorn });
    cast(&mut game, second, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: scorn });
    target(&mut game, Target::Spell(second));
    assert_eq!(
        game.mana_payment_domain().unwrap().required,
        [0, 1, 0, 0, 0, 0]
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
}

#[test]
fn founding_the_third_path_deploys_a_free_spell_mills_and_casts_a_paid_copy() {
    let player = Player::P0;
    let foe = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "Founding the Third Path", Zone::Hand);
        let hand_shock = put(&mut game, player, "Shock", Zone::Hand);
        let hand_murder = put(&mut game, player, "Murder", Zone::Hand);
        let grave_shock = put(&mut game, player, "Shock", Zone::Graveyard);
        start_chapter(&mut game, saga, chapter);
        if chapter == 2 {
            target(&mut game, Target::Player(foe));
            settle(&mut game);
            assert_eq!(game.state.players[foe.index()].library.len(), 4);
            continue;
        }
        if chapter == 3 {
            target(&mut game, Target::Card(grave_shock));
        }
        resolve(&mut game);
        if chapter == 1 {
            let object = game.object_ref(hand_murder);
            reject(
                &mut game,
                Action::CastFreeDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            let object = game.object_ref(hand_shock);
            act(
                &mut game,
                Action::CastFreeDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
        } else {
            assert_eq!(game.object_view(grave_shock).zone, Zone::Exile);
            choose(&mut game, |action| {
                matches!(action, Action::CastExiledDuringResolution { .. })
            });
        }
        target(&mut game, Target::Player(foe));
        pay_if_needed(&mut game);
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut game, Action::FinishResolutionCasts);
        }
        settle(&mut game);
        assert_eq!(game.state.players[foe.index()].life, 18);
    }
}

#[test]
fn frostfist_strider_stuns_an_opposing_creature_and_wards_its_own_source() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(player);
    let strider = put(&mut game, player, "Frostfist Strider", Zone::Hand);
    let enemy = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, strider, None);
    resolve(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    target(&mut game, Target::Card(enemy));
    settle(&mut game);
    assert!(game.object_view(enemy).tapped);
    assert_eq!(game.counter_count(enemy, CounterKind::Stun), 1);

    act(&mut game, Action::Pass);
    let removal = put(&mut game, foe, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(strider)));
    assert_eq!(game.state.stack.len(), 2);
    resolve(&mut game);
    assert_eq!(
        game.observe(foe).resolution_payment.unwrap().cost.generic,
        2
    );
    act(&mut game, Action::DeclineResolutionMana);
    assert!(game.on_battlefield(strider));
    assert_eq!(game.object_view(removal).zone, Zone::Graveyard);
}

#[test]
fn haughty_djinn_counts_its_own_graveyard_and_reduces_only_instant_and_sorcery_spells() {
    let player = Player::P0;
    let mut game = scenario(player);
    let djinn = put(&mut game, player, "Haughty Djinn", Zone::Battlefield);
    let instant = put(&mut game, player, "Shock", Zone::Graveyard);
    put(&mut game, player, "Divination", Zone::Graveyard);
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let spell = put(&mut game, player, "Impulse", Zone::Hand);
    let creature = put(&mut game, player, "Soaring Drake", Zone::Hand);
    assert!(game.keywords(djinn).contains(Keywords::FLYING));
    assert_eq!(stats(&game, djinn), (2, 4));
    game.move_object(instant, Zone::Exile);
    assert_eq!(stats(&game, djinn), (1, 4));
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: creature });
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
}

fn advance_to_blocks(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    for _ in 0..10 {
        if game.state.pending == Pending::Blockers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("the declaration did not reach blockers");
}

#[test]
fn haunting_figment_is_unblockable_after_an_instant_and_attacks_with_vigilance() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(player);
    let figment = put(&mut game, player, "Haunting Figment", Zone::Battlefield);
    let blocker = put(&mut game, foe, "Hill Giant", Zone::Battlefield);
    let mut before_cast = game.clone();
    advance_to_blocks(&mut before_cast, figment);
    let attempt = Action::Block {
        blocker,
        attacker: figment,
    };
    assert!(before_cast.legal_actions().contains(&attempt));
    assert!(!before_cast.object_view(figment).tapped);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(foe)));
    settle(&mut game);
    advance_to_blocks(&mut game, figment);
    reject(&mut game, attempt);
    assert!(!game.object_view(figment).tapped);
}

#[test]
fn impede_momentum_taps_places_three_stun_counters_and_scries() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Impede Momentum", Zone::Hand);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(victim)));
    resolve(&mut game);
    assert!(game.object_view(victim).tapped);
    assert_eq!(game.counter_count(victim, CounterKind::Stun), 3);
    scry_to_top(&mut game, player, 1);
    let join = put(&mut game, player, "Join Forces", Zone::Hand);
    cast(&mut game, join, Some(Target::Card(victim)));
    settle(&mut game);
    assert!(game.object_view(victim).tapped);
    assert_eq!(game.counter_count(victim, CounterKind::Stun), 2);
}

#[test]
fn impulse_privately_takes_one_and_places_the_three_others_in_chosen_order() {
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Impulse", Zone::Hand);
    let cards = ["Shock", "Opt", "Bear Cub", "Plains"]
        .map(|name| put(&mut game, player, name, Zone::Library));
    cast(&mut game, spell, None);
    resolve(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .candidates
            .len(),
        4
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: cards[1] });
    act(&mut game, Action::FinishLibrarySelection);
    for card in [cards[2], cards[0], cards[3]] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    assert_eq!(
        &game.state.players[player.index()].library[..3],
        &[cards[3], cards[0], cards[2]]
    );
}

#[test]
fn joint_exploration_can_deploy_the_land_it_just_drew_only_when_kicked() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Joint Exploration", Zone::Hand);
        let top = put(&mut game, player, "Mountain", Zone::Library);
        cast_kicked(&mut game, spell, kicked);
        resolve(&mut game);
        for (card, destination) in [
            (top, LibraryDestination::Top),
            (
                game.state.players[player.index()].library[7],
                LibraryDestination::Bottom,
            ),
        ] {
            act(&mut game, Action::ArrangeLibrary { card, destination });
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        if kicked {
            let object = game.object_ref(top);
            act(&mut game, Action::PutHandLand { object });
            assert!(game.on_battlefield(top));
            assert!(!game.object_view(top).tapped);
            assert!(!game.state.land_played);
        } else {
            assert_eq!(game.object_view(top).zone, Zone::Hand);
        }
    }
}

#[test]
fn phasing_of_zhalfir_locks_the_exact_target_and_replaces_only_destroyed_creatures() {
    let player = Player::P1;
    let foe = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "The Phasing of Zhalfir", Zone::Hand);
        let target_id = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
        let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let survives = put(&mut game, player, "Darksteel Colossus", Zone::Battlefield);
        let land = put(&mut game, foe, "Forest", Zone::Battlefield);
        start_chapter(&mut game, saga, chapter);
        if chapter <= 2 {
            for card in [saga, land] {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(card),
                    },
                );
            }
            target(&mut game, Target::Card(target_id));
            settle(&mut game);
            game.phase_in_for_untap(foe);
            assert_eq!(game.object_view(target_id).zone, Zone::PhasedOut);
            let saga_ref = game.object_ref(saga);
            game.change_controller(saga_ref, foe);
            game.change_controller(saga_ref, player);
            game.phase_in_for_untap(foe);
            assert!(game.on_battlefield(target_id));
        } else {
            settle(&mut game);
            assert_eq!(game.object_view(target_id).zone, Zone::Graveyard);
            assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
            assert!(game.on_battlefield(survives));
            assert!(game.on_battlefield(land));
            for controller in [player, foe] {
                let tokens: Vec<_> = game.controlled_token_ids(controller).collect();
                assert_eq!(tokens.len(), 1);
                assert_eq!(
                    game.object_view(tokens[0]).card,
                    Card::from_catalogue_id(6977)
                );
                assert_eq!(stats(&game, tokens[0]), (2, 2));
            }
        }
    }
}

#[test]
fn phyrexian_espionage_draws_two_and_only_the_kicked_spell_forces_a_discard() {
    let player = Player::P0;
    let foe = player.other();
    for kicked in [false, true] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Phyrexian Espionage", Zone::Hand);
        let discard = put(&mut game, foe, "Shock", Zone::Hand);
        let keep = put(&mut game, foe, "Forest", Zone::Hand);
        cast_kicked(&mut game, spell, kicked);
        resolve(&mut game);
        assert_eq!(game.hand_count(player), 2);
        if kicked {
            assert_eq!(game.actor(), Some(foe));
            act(&mut game, Action::Discard { card: discard });
        }
        assert_eq!(
            game.object_view(discard).zone,
            if kicked { Zone::Graveyard } else { Zone::Hand }
        );
        assert_eq!(game.object_view(keep).zone, Zone::Hand);
    }
}

#[test]
fn pixies_kicker_adds_counters_and_its_tap_ability_replaces_a_controlled_lands_basic_type() {
    let player = Player::P1;
    let mut game = scenario(player);
    let pixie = put(&mut game, player, "Pixie Illusionist", Zone::Hand);
    let land = put(&mut game, player, "Llanowar Wastes", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let mut no_kick = game.clone();
    cast_kicked(&mut no_kick, pixie, false);
    settle(&mut no_kick);
    assert_eq!(stats(&no_kick, pixie), (1, 1));
    cast_kicked(&mut game, pixie, true);
    settle(&mut game);
    assert_eq!(game.counter_count(pixie, CounterKind::PlusOne), 2);
    assert!(game.keywords(pixie).contains(Keywords::FLYING));
    reject(&mut game, announce_ability(pixie, 0));
    game.state.objects[pixie as usize].summoning_sick = false;
    act(&mut game, announce_ability(pixie, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target(&mut game, Target::Card(land));
    pay_if_needed(&mut game);
    resolve(&mut game);
    act(
        &mut game,
        Action::ChooseBasicLandType {
            land_type: BasicLandType::Island,
        },
    );
    assert!(game.object_view(pixie).tapped);
    assert!(game.has_subtype(land, "Island"));
    game.finish_cleanup();
    assert!(!game.has_subtype(land, "Island"));
}

#[test]
fn protect_the_negotiators_counts_its_kicked_soldier_before_the_payment() {
    let player = Player::P1;
    let foe = player.other();
    for kicked in [false, true] {
        let mut game = scenario(foe);
        let protect = put(&mut game, player, "Protect the Negotiators", Zone::Hand);
        let enemy_spell = put(&mut game, foe, "Shock", Zone::Hand);
        put(&mut game, player, "Bear Cub", Zone::Battlefield);
        cast(&mut game, enemy_spell, Some(Target::Player(player)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: protect });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        target(&mut game, Target::Spell(enemy_spell));
        pay(&mut game);
        resolve(&mut game);
        assert_eq!(soldier_count(&game, player), usize::from(kicked));
        assert_eq!(
            game.observe(foe).resolution_payment.unwrap().cost.generic,
            if kicked { 2 } else { 1 }
        );
        act(&mut game, Action::DeclineResolutionMana);
        assert_eq!(game.object_view(enemy_spell).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn ronas_vortex_returns_the_targets_owners_card_to_the_correct_zone() {
    let player = Player::P0;
    let foe = player.other();
    for kicked in [false, true] {
        let mut game = scenario(player);
        let vortex = put(&mut game, player, "Rona's Vortex", Zone::Hand);
        let victim = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let same_controller = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        game.change_controller(game.object_ref(victim), foe);
        act(&mut game, Action::AnnounceCast { card: vortex });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(same_controller),
            },
        );
        target(&mut game, Target::Card(victim));
        pay(&mut game);
        settle(&mut game);
        if kicked {
            assert_eq!(game.object_view(victim).zone, Zone::Library);
            assert_eq!(game.state.players[player.index()].library[0], victim);
        } else {
            assert_eq!(game.object_view(victim).zone, Zone::Hand);
            assert_eq!(game.hand_count(player), 1);
            assert_eq!(game.hand_count(foe), 0);
        }
    }
}

#[test]
fn silver_scrutiny_caps_off_turn_x_but_keeps_a_larger_main_phase_x() {
    let player = Player::P1;
    let mut root = scenario(player);
    let scrutiny = put(&mut root, player, "Silver Scrutiny", Zone::Hand);
    let mut off_turn = root.clone();
    off_turn.state.active = player.other();
    off_turn.state.step = Step::End;
    for (game, value) in [(&mut off_turn, 3), (&mut root, 4)] {
        act(game, Action::AnnounceCast { card: scrutiny });
        if value == 3 {
            reject(game, Action::ChooseX { value: 4 });
        }
        act(game, Action::ChooseX { value });
        pay(game);
        settle(game);
        assert_eq!(game.hand_count(player), value as usize);
    }
}

#[test]
fn soaring_drake_is_a_flying_two_three_that_ground_creatures_cannot_block() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let drake = put(&mut game, player, "Soaring Drake", Zone::Hand);
    let ground = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    let flying = put(&mut game, foe, "Serra Angel", Zone::Battlefield);
    cast(&mut game, drake, None);
    settle(&mut game);
    assert_eq!(stats(&game, drake), (2, 3));
    assert!(game.keywords(drake).contains(Keywords::FLYING));
    game.state.objects[drake as usize].summoning_sick = false;
    advance_to_blocks(&mut game, drake);
    reject(
        &mut game,
        Action::Block {
            blocker: ground,
            attacker: drake,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: flying,
        attacker: drake
    }));
}

#[test]
fn sphinx_reveals_its_domain_cards_for_the_opponent_to_split_and_wards_itself() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(player);
    let sphinx = put(
        &mut game,
        player,
        "Sphinx of Clear Skies",
        Zone::Battlefield,
    );
    let first = put(&mut game, player, "Shock", Zone::Library);
    let second = put(&mut game, player, "Opt", Zone::Library);
    let hidden = game.state.players[player.index()].library[7];
    put(&mut game, player, "Plains", Zone::Battlefield);
    put(&mut game, player, "Island", Zone::Battlefield);
    put(&mut game, player, "Island", Zone::Battlefield);
    assert!(game.keywords(sphinx).contains(Keywords::FLYING));
    let mut ward = game.clone();
    act(&mut ward, Action::Pass);
    let removal = put(&mut ward, foe, "Murder", Zone::Hand);
    cast(&mut ward, removal, Some(Target::Card(sphinx)));
    resolve(&mut ward);
    assert_eq!(
        ward.observe(foe).resolution_payment.unwrap().cost.generic,
        2
    );
    act(&mut ward, Action::DeclineResolutionMana);
    assert!(ward.on_battlefield(sphinx));

    unblocked_damage_trigger(&mut game, sphinx);
    resolve(&mut game);
    assert_eq!(game.actor(), Some(foe));
    for viewer in [player, foe] {
        let view = game.observe(viewer).library_piles.unwrap();
        assert_eq!(
            view.remaining.iter().map(|c| c.id).collect::<Vec<_>>(),
            [second, first]
        );
        assert!(!view.remaining.iter().any(|c| c.id == hidden));
    }
    for (card, pile) in [(first, LibraryPile::First), (second, LibraryPile::Second)] {
        let object = game.object_ref(card);
        act(&mut game, Action::AssignLibraryPile { object, pile });
    }
    assert_eq!(game.actor(), Some(player));
    act(
        &mut game,
        Action::ChooseLibraryPile {
            pile: LibraryPile::Second,
        },
    );
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
}

#[test]
fn talas_lookout_privately_keeps_one_of_two_cards_when_it_dies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let lookout = put(&mut game, player, "Talas Lookout", Zone::Battlefield);
    let removal = put(&mut game, player, "Murder", Zone::Hand);
    let keep = put(&mut game, player, "Shock", Zone::Library);
    let discard = put(&mut game, player, "Opt", Zone::Library);
    assert!(game.keywords(lookout).contains(Keywords::FLYING));
    cast(&mut game, removal, Some(Target::Card(lookout)));
    resolve(&mut game);
    resolve(&mut game);
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: keep });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(keep).zone, Zone::Hand);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn tidepool_turtle_can_pay_to_scry_without_tapping() {
    let player = Player::P1;
    let mut game = scenario(player);
    let turtle = put(&mut game, player, "Tidepool Turtle", Zone::Battlefield);
    let top = put(&mut game, player, "Shock", Zone::Library);
    assert_eq!(stats(&game, turtle), (2, 5));
    game.state.objects[turtle as usize].tapped = true;
    act(&mut game, announce_ability(turtle, 0));
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0, 1, 0, 0, 0, 0]);
    assert_eq!(domain.generic, 2);
    pay(&mut game);
    resolve(&mut game);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[player.index()].library[0], top);
}

#[test]
fn ajani_compleated_and_all_loyalty_abilities_use_the_typed_costs_and_emblem() {
    let player = Player::P0;
    let foe = player.other();
    let mut root = scenario(player);
    let ajani = put(&mut root, player, "Ajani, Sleeper Agent", Zone::Hand);
    let ally = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut root, foe, "Bear Cub", Zone::Battlefield);
    act(&mut root, Action::AnnounceCast { card: ajani });
    let choices = root.observe(player).cost_choices;
    assert_eq!(choices.len(), 3);

    let mut life_paid = root.clone();
    let route = choices
        .iter()
        .find(|route| route.phyrexian_life == Some(2))
        .unwrap()
        .index;
    act(&mut life_paid, Action::ChooseSpellCost { cost: route });
    for _ in 0..10 {
        if life_paid.state.pending == Pending::Priority {
            break;
        }
        choose(&mut life_paid, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
    }
    settle(&mut life_paid);
    assert_eq!(life_paid.counter_count(ajani, CounterKind::Loyalty), 2);
    assert_eq!(life_paid.state.players[player.index()].life, 18);
    let route = choices
        .iter()
        .find(|route| route.phyrexian_life.unwrap_or(0) == 0)
        .unwrap()
        .index;
    act(&mut root, Action::ChooseSpellCost { cost: route });
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.counter_count(ajani, CounterKind::Loyalty), 4);

    for (name, into_hand) in [("Bear Cub", true), ("Forest", false)] {
        let mut plus = root.clone();
        let top = put(&mut plus, player, name, Zone::Library);
        act(&mut plus, announce_ability(ajani, 0));
        pay_if_needed(&mut plus);
        resolve(&mut plus);
        let seen = plus.observe(foe).last_library_reveal.unwrap().revealed;
        assert_eq!(
            (seen.object, seen.card),
            (RevealedLibraryCard::FACE_ONLY, plus.object_view(top).card)
        );
        if into_hand {
            assert_eq!(plus.object_view(top).zone, Zone::Hand);
        } else {
            act(&mut plus, Action::OrderLibraryBottom { card: top });
            assert_eq!(plus.state.players[player.index()].library[0], top);
        }
    }

    let mut distribute = root.clone();
    act(&mut distribute, announce_ability(ajani, 1));
    for card in [ally, enemy] {
        act(
            &mut distribute,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(&mut distribute, Action::FinishTargets);
    reject(&mut distribute, Action::AllocateTargetAmount { amount: 0 });
    act(&mut distribute, Action::AllocateTargetAmount { amount: 2 });
    act(&mut distribute, Action::AllocateTargetAmount { amount: 1 });
    pay_if_needed(&mut distribute);
    settle(&mut distribute);
    for (card, count) in [(ally, 2), (enemy, 1)] {
        assert_eq!(distribute.counter_count(card, CounterKind::PlusOne), count);
        assert!(distribute.keywords(card).contains(Keywords::VIGILANCE));
    }

    root.add_counter(ajani, CounterKind::Loyalty, 2);
    act(&mut root, announce_ability(ajani, 2));
    pay_if_needed(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(ajani).zone, Zone::Graveyard);
    assert!(
        root.observe(player)
            .objects
            .iter()
            .any(|object| object.zone == Zone::Command
                && object.card == Card::from_catalogue_id(6981))
    );
    for name in ["Shock", "Bear Cub", "Karn, Living Legacy"] {
        let card = put(&mut root, player, name, Zone::Hand);
        cast(
            &mut root,
            card,
            (name == "Shock").then_some(Target::Player(foe)),
        );
        if name != "Shock" {
            target(&mut root, Target::Player(foe));
        }
        settle(&mut root);
    }
    assert_eq!(root.state.players[foe.index()].poison_counters, 4);
}

#[test]
fn aron_sacrifices_another_creature_and_puts_counters_only_on_his_controllers_creatures() {
    let player = Player::P1;
    let mut game = scenario(player);
    let aron = put(&mut game, player, "Aron, Benalia's Ruin", Zone::Battlefield);
    let sacrifice = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(aron).contains(Keywords::MENACE));
    act(&mut game, announce_ability(aron, 0));
    let object = game.object_ref(aron);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert!(game.object_view(aron).tapped);
    assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(aron, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(rival, CounterKind::PlusOne), 0);
}

#[test]
fn astor_reveals_one_vehicle_or_equipment_and_grants_equip_one_and_crew_one() {
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let astor = put(&mut game, player, "Astor, Bearer of Blades", Zone::Hand);
    let equipment = put(&mut game, player, "Red Mage's Rapier", Zone::Battlefield);
    let vehicle = put(&mut game, player, "Detention Chariot", Zone::Battlefield);
    let pilot = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let take = put(&mut game, player, "Detention Chariot", Zone::Library);
    let skip = put(&mut game, player, "Bear Cub", Zone::Library);
    cast(&mut game, astor, None);
    resolve(&mut game);
    resolve(&mut game);
    assert!(game.observe(foe).library_selection.is_none());
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        7
    );
    reject(&mut game, Action::SelectLibrary { card: skip });
    act(&mut game, Action::SelectLibrary { card: take });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(take).zone, Zone::Hand);
    assert!(
        game.observe(foe)
            .known_hand
            .contains(&game.object_ref(take))
    );

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    let grantor = game.object_ref(astor);
    let source = game.object_ref(equipment);
    act(
        &mut game,
        Action::AnnounceSubtypeGrant {
            source,
            grantor,
            ability: 0,
        },
    );
    target(&mut game, Target::Card(pilot));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(pilot))
    );
    let source = game.object_ref(vehicle);
    act(
        &mut game,
        Action::AnnounceSubtypeGrant {
            source,
            grantor,
            ability: 1,
        },
    );
    assert_eq!(game.observe(player).crew_choice.unwrap().minimum, 1);
    let object = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.is_creature(vehicle));
}

#[test]
fn baird_checks_power_above_base_at_both_times() {
    let player = Player::P1;
    let mut root = scenario(player);
    put(
        &mut root,
        player,
        "Baird, Argivian Recruiter",
        Zone::Battlefield,
    );
    let ally = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut root, player.other(), "Bear Cub", Zone::Battlefield);
    root.add_counter(enemy, CounterKind::PlusOne, 1);
    root.state.step = Step::Main2;
    let mut no_change = root.clone();
    resolve(&mut no_change);
    assert!(no_change.state.stack.is_empty());
    root.add_counter(ally, CounterKind::PlusOne, 1);
    resolve(&mut root);
    assert_eq!(root.state.stack.len(), 1);
    let mut ceases = root.clone();
    ceases.move_object(ally, Zone::Graveyard);
    settle(&mut ceases);
    assert_eq!(soldier_count(&ceases, player), 0);
    settle(&mut root);
    assert_eq!(soldier_count(&root, player), 1);
}

#[test]
fn bortuk_only_triggers_on_a_cast_then_uses_live_domain_to_choose_the_destination() {
    let player = Player::P0;
    let mut root = scenario(player);
    let bortuk = put(&mut root, player, "Bortuk Bonerattle", Zone::Hand);
    let own = put(&mut root, player, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut root, player.other(), "Bear Cub", Zone::Graveyard);
    let forest = put(&mut root, player, "Forest", Zone::Battlefield);
    put(&mut root, player, "Plains", Zone::Battlefield);
    let mut no_cast = root.clone();
    no_cast.move_object(bortuk, Zone::Battlefield);
    no_cast.prepare_triggers();
    assert!(no_cast.state.stack.is_empty());

    cast(&mut root, bortuk, None);
    resolve(&mut root);
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target(&mut root, Target::Card(own));
    let mut short = root.clone();
    short.move_object(forest, Zone::Graveyard);
    settle(&mut short);
    assert_eq!(short.object_view(own).zone, Zone::Hand);
    settle(&mut root);
    assert!(root.on_battlefield(own));
}

#[test]
fn elas_counts_other_controlled_creatures_on_both_entry_and_death() {
    let player = Player::P1;
    let foe = player.other();
    let mut game = scenario(player);
    let elas = put(
        &mut game,
        player,
        "Elas il-Kor, Sadistic Pilgrim",
        Zone::Hand,
    );
    let ally = put(&mut game, player, "Bear Cub", Zone::Hand);
    let enemy = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
    cast(&mut game, elas, None);
    settle(&mut game);
    assert!(game.keywords(elas).contains(Keywords::DEATHTOUCH));
    assert_eq!(game.state.players[player.index()].life, 20);
    cast(&mut game, ally, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    for (victim, life) in [(enemy, 20), (ally, 19)] {
        let murder = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, murder, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.state.players[foe.index()].life, life);
    }
}

#[test]
fn ertai_may_decline_or_counter_a_stack_item_or_destroy_another_permanent_with_a_draw() {
    let player = Player::P0;
    let foe = player.other();
    let mut root = scenario(foe);
    let ertai = put(&mut root, player, "Ertai Resurrected", Zone::Hand);
    let enemy = put(&mut root, foe, "Bear Cub", Zone::Battlefield);
    let shock = put(&mut root, foe, "Shock", Zone::Hand);
    cast(&mut root, shock, Some(Target::Player(player)));
    act(&mut root, Action::Pass);
    cast(&mut root, ertai, None);
    resolve(&mut root);
    assert!(root.keywords(ertai).contains(Keywords::FLASH));
    for mode in 0..3 {
        let mut game = root.clone();
        act(&mut game, Action::ChooseMode { mode });
        match mode {
            1 => target(&mut game, Target::Spell(shock)),
            2 => {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(ertai),
                    },
                );
                target(&mut game, Target::Card(enemy));
            }
            _ => {
                assert_eq!(game.state.stack.len(), 1);
                assert_eq!(game.state.stack[0].source.unwrap().id, shock);
            }
        }
        settle(&mut game);
        assert_eq!(game.hand_count(foe), usize::from(mode != 0));
        assert_eq!(
            game.state.players[player.index()].life,
            if mode == 1 { 20 } else { 18 }
        );
        assert_eq!(
            game.object_view(enemy).zone,
            if mode == 2 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn ertai_draws_for_the_ability_controller_after_the_source_was_sacrificed() {
    let owner = Player::P0;
    let controller = owner.other();
    let mut game = scenario(controller);
    let land = put(&mut game, owner, "Evolving Wilds", Zone::Battlefield);
    game.state.objects[land as usize].controller = controller;
    let ertai = put(&mut game, owner, "Ertai Resurrected", Zone::Hand);
    act(&mut game, announce_ability(land, 0));
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    let ability = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, ertai, None);
    resolve(&mut game);
    act(&mut game, Action::ChooseMode { mode: 1 });
    target(&mut game, Target::Stack(ability));
    settle(&mut game);
    assert_eq!(game.hand_count(controller), 1);
    assert_eq!(game.hand_count(owner), 0);
    assert_eq!(game.library_card_count(controller), 7);
    assert!(game.state.stack.is_empty());
}

#[test]
fn ivy_optionally_copies_a_spell_with_one_other_creature_target_to_itself() {
    let player = Player::P1;
    let foe = player.other();
    let mut root = scenario(foe);
    let ivy = put(
        &mut root,
        player,
        "Ivy, Gleeful Spellthief",
        Zone::Battlefield,
    );
    let other = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut root, foe, "Shock", Zone::Hand);
    assert!(root.keywords(ivy).contains(Keywords::FLYING));
    let mut direct = root.clone();
    cast(&mut direct, shock, Some(Target::Card(ivy)));
    assert_eq!(direct.state.stack.len(), 1);

    cast(&mut root, shock, Some(Target::Card(other)));
    resolve(&mut root);
    assert_eq!(root.actor(), Some(player));
    for accept in [false, true] {
        let mut game = root.clone();
        act(&mut game, Action::ChooseOptional { accept });
        if accept {
            let copy = game.state.stack.last().unwrap();
            assert!(copy.is_copy);
            assert_eq!(copy.controller, player);
            assert_eq!(copy.targets[0].target, Target::Card(ivy));
        }
        settle(&mut game);
        assert_eq!(game.object_view(other).damage, 2);
        assert_eq!(
            game.object_view(ivy).zone,
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn jhoira_samples_ingenuity_after_counter_placement_then_privately_deploys_an_artifact() {
    let player = Player::P0;
    let mut game = scenario(player);
    let jhoira = put(
        &mut game,
        player,
        "Jhoira, Ageless Innovator",
        Zone::Battlefield,
    );
    let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Hand);
    let large = put(&mut game, player, "Detention Chariot", Zone::Hand);
    let bear = put(&mut game, player, "Bear Cub", Zone::Hand);
    act(&mut game, announce_ability(jhoira, 0));
    pay_if_needed(&mut game);
    assert!(game.object_view(jhoira).tapped);
    resolve(&mut game);
    assert_eq!(game.counter_count(jhoira, CounterKind::Ingenuity), 2);
    assert!(game.observe(player.other()).effect_choice.is_none());
    for card in [large, bear] {
        let object = game.object_ref(card);
        reject(&mut game, Action::PutHandPermanent { object });
    }
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineHandEntry);
    assert_eq!(decline.object_view(boots).zone, Zone::Hand);
    assert_eq!(decline.counter_count(jhoira, CounterKind::Ingenuity), 2);
    let object = game.object_ref(boots);
    act(&mut game, Action::PutHandPermanent { object });
    assert!(game.on_battlefield(boots));
}
