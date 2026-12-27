//! Played M19 black and red layer, loyalty, exile, and library effects.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn enters(game: &mut Game, name: &str) -> CardId {
    let card = cast_named(game, name, None);
    settle(game);
    card
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn attackers(game: &mut Game, attacker: CardId) {
    game.state.objects[attacker as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

#[test]
fn apex_of_power_from_hand_grants_seven_exact_exiles_and_one_color_of_ten_mana() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Forest", Zone::Library);
    let escaped = put(&mut game, P, "Shock", Zone::Library);
    let untouched = game.state.players[P.index()].library[0];
    cast_named(&mut game, "Apex of Power", None);
    pass_pair(&mut game);
    let blue = game.state.players[P.index()].mana[1];
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(escaped).zone, Zone::Exile);
    assert_eq!(game.object_view(untouched).zone, Zone::Library);
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 10, 0, 0, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana[1], blue + 10);
    let actions = game.legal_actions();
    let shock = game.object_ref(escaped);
    let forest = game.object_ref(land);
    assert!(actions.iter().any(|action| matches!(
        action, Action::AnnounceExileAllowance { object, .. } if *object == shock
    )));
    assert!(!actions.iter().any(|action| matches!(
        action, Action::PlayExileAllowanceLand { object, .. } if *object == forest
    )));
}

#[test]
fn arisen_gorgon_uses_only_a_live_controlled_liliana_planeswalker() {
    let mut game = scenario(P);
    let gorgon = enters(&mut game, "Arisen Gorgon");
    let foreign = put(
        &mut game,
        Q,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(foreign, CounterKind::Loyalty, 6);
    assert!(!game.keywords(gorgon).contains(Keywords::DEATHTOUCH));
    let reference = game.object_ref(foreign);
    game.change_controller(reference, P);
    assert!(game.keywords(gorgon).contains(Keywords::DEATHTOUCH));
    game.move_object(foreign, Zone::Exile);
    assert!(!game.keywords(gorgon).contains(Keywords::DEATHTOUCH));
}

#[test]
fn infernal_reckoning_exiles_only_a_colorless_creature_and_gains_its_last_power() {
    let mut game = scenario(P);
    let gray = put(&mut game, Q, "Diamond Knight", Zone::Battlefield);
    game.add_counter(gray, CounterKind::PlusOne, 3);
    let colored = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let power = stats(&game, gray).0;
    let spell = put(&mut game, P, "Infernal Reckoning", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(colored),
        },
    );
    choose_target(&mut game, Target::Card(gray));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(gray).zone, Zone::Exile);
    assert_eq!(game.state.players[P.index()].life, 20 + power);
}

#[test]
fn inferno_hellion_shuffles_after_its_own_attack_and_ignores_a_new_incarnation() {
    let mut game = scenario(P);
    let hellion = enters(&mut game, "Inferno Hellion");
    assert!(game.keywords(hellion).contains(Keywords::TRAMPLE));
    attackers(&mut game, hellion);
    let mut blink = game.clone();
    blink.move_object(hellion, Zone::Exile);
    blink.move_object(hellion, Zone::Battlefield);
    for branch in [&mut game, &mut blink] {
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(branch);
    }
    assert_eq!(game.object_view(hellion).zone, Zone::Library);
    assert_eq!(blink.object_view(hellion).zone, Zone::Battlefield);
}

#[test]
fn isareth_pays_x_then_targets_the_matching_own_card_and_leaves_an_exact_replacement() {
    let mut game = scenario(P);
    let isareth = enters(&mut game, "Isareth the Awakener");
    let bear = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let wrong = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    assert!(game.keywords(isareth).contains(Keywords::DEATHTOUCH));
    attackers(&mut game, isareth);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    for card in [wrong, foreign] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    choose_target(&mut game, Target::Card(bear));
    game.move_object(isareth, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::Corpse), 1);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    game.remove_all_counters(bear);
    game.move_object(bear, Zone::Hand);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
}

#[test]
fn lightning_mare_cannot_be_countered_or_blocked_by_blue_and_can_pump() {
    let mut game = scenario(P);
    let opponent = put(&mut game, Q, "Counterspell", Zone::Hand);
    let blue = put(&mut game, Q, "Cloudkin Seer", Zone::Battlefield);
    let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let mare = cast_named(&mut game, "Lightning Mare", None);
    act(&mut game, Action::Pass);
    cast(&mut game, opponent, Some(Target::Spell(mare)));
    settle(&mut game);
    assert_eq!(game.object_view(mare).zone, Zone::Battlefield);
    activate(&mut game, mare, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, mare), (4, 1));
    attackers(&mut game, mare);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: blue,
            attacker: mare,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: green,
            attacker: mare,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn lilianas_contract_draws_four_loses_four_and_wins_only_with_distinct_demons() {
    let mut game = scenario(P);
    enters(&mut game, "Liliana's Contract");
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.state.players[P.index()].life, 16);
    for name in [
        "Demon of Catastrophes",
        "Demon of Catastrophes",
        "Rune-Scarred Demon",
        "Abyssal Harvester",
    ] {
        put(&mut game, P, name, Zone::Battlefield);
    }
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    put(&mut game, P, "Desecration Demon", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
}

#[test]
fn lilianas_spoils_discards_from_its_target_then_privately_selects_a_black_card() {
    let mut game = scenario(P);
    let card = put(&mut game, Q, "Forest", Zone::Hand);
    let black = put(&mut game, P, "Walking Corpse", Zone::Library);
    let red = put(&mut game, P, "Shock", Zone::Library);
    cast_named(&mut game, "Liliana's Spoils", Some(Target::Player(Q)));
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card });
    assert!(game.observe(P).library_selection.is_some());
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: red });
    act(&mut game, Action::SelectLibrary { card: black });
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(black).zone, Zone::Hand);
    assert_eq!(game.object_view(red).zone, Zone::Library);
}

#[test]
fn liliana_untouched_by_death_mills_drains_counts_owned_zombies_and_grants_graveyard_casts() {
    let mut game = scenario(P);
    let walker = enters(&mut game, "Liliana, Untouched by Death");
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let live = put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let milled = put(&mut game, P, "Walking Corpse", Zone::Library);
    let mut plus = game.clone();
    activate(&mut plus, walker, 0, None);
    settle(&mut plus);
    assert_eq!(plus.object_view(milled).zone, Zone::Graveyard);
    assert_eq!(
        (plus.state.players[0].life, plus.state.players[1].life),
        (22, 18)
    );

    let mut minus = game.clone();
    activate(&mut minus, walker, 1, Some(Target::Card(victim)));
    settle(&mut minus);
    assert_eq!(stats(&minus, victim), (5, 5));
    assert_eq!(stats(&minus, foreign), (2, 2));
    assert_eq!(stats(&minus, live), (2, 2));

    activate(&mut game, walker, 2, None);
    settle(&mut game);
    let card = put(&mut game, P, "Walking Corpse", Zone::Graveyard);
    let permission = game.observe(P).paid_graveyard_cast_permissions[0];
    assert_eq!(permission.spell_subtype, Some("Zombie"));
    let object = game.object_ref(card);
    act(
        &mut game,
        Action::AnnounceGraveyardPaid {
            object,
            permission: permission.id,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
}

#[test]
fn liliana_the_necromancer_loses_life_returns_a_card_and_recovers_destroyed_creatures() {
    let mut game = scenario(P);
    let walker = enters(&mut game, "Liliana, the Necromancer");
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let reserve = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let mut plus = game.clone();
    activate(&mut plus, walker, 0, Some(Target::Player(P)));
    settle(&mut plus);
    assert_eq!(plus.state.players[P.index()].life, 18);
    let mut minus = game.clone();
    activate(&mut minus, walker, 1, Some(Target::Card(reserve)));
    settle(&mut minus);
    assert_eq!(minus.object_view(reserve).zone, Zone::Hand);

    game.add_counter(walker, CounterKind::Loyalty, 4);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: walker,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    for card in [first, second] {
        choose_target(&mut game, Target::Card(card));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    pass_pair(&mut game);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectGraveyardReturn { object });
    }
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(
            (
                game.object_view(card).zone,
                game.object_view(card).controller
            ),
            (Zone::Battlefield, P)
        );
    }
}

#[test]
fn nightmares_thirst_samples_gross_life_gain_after_its_own_gain() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    cast_named(&mut game, "Sovereign's Bite", Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    cast_named(&mut game, "Nightmare's Thirst", Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(stats(&game, victim), (2, 2));
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn phylactery_lich_enters_after_the_artifact_choice_and_sacrifices_when_it_is_gone() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Candy Trail", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Candy Trail", Zone::Battlefield);
    let lich = cast_named(&mut game, "Phylactery Lich", None);
    pass_pair(&mut game);
    let wrong = game.object_ref(foreign);
    reject(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(wrong),
        },
    );
    let artifact = game.object_ref(own);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(artifact),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(own, CounterKind::Phylactery), 1);
    assert!(game.keywords(lich).contains(Keywords::INDESTRUCTIBLE));
    cast_named(&mut game, "Smelt", Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(lich).zone, Zone::Graveyard);
}

#[test]
fn plague_mare_shrinks_only_opposing_creatures_and_prohibits_white_blockers() {
    let mut game = scenario(P);
    let white = put(&mut game, Q, "Ajani's Pridemate", Zone::Battlefield);
    let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let mare = enters(&mut game, "Plague Mare");
    assert_eq!(stats(&game, green), (1, 1));
    assert_eq!(stats(&game, own), (2, 2));
    attackers(&mut game, mare);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: white,
            attacker: mare,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: green,
            attacker: mare,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn rise_from_the_grave_retains_original_color_and_type_under_its_new_controller() {
    let mut game = scenario(P);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Graveyard);
    cast_named(&mut game, "Rise from the Grave", Some(Target::Card(giant)));
    settle(&mut game);
    let raised = game.object_view(giant);
    assert_eq!(
        (raised.zone, raised.owner, raised.controller),
        (Zone::Battlefield, Q, P)
    );
    assert_eq!(raised.colors, 12);
    assert!(raised.has_subtype("Giant") && raised.has_subtype("Zombie"));
    game.move_object(giant, Zone::Exile);
    game.move_object(giant, Zone::Battlefield);
    assert!(!game.has_subtype(giant, "Zombie"));
}

#[test]
fn sarkhans_dragonfire_damages_then_reveals_only_the_selected_red_card() {
    let mut game = scenario(P);
    let red = put(&mut game, P, "Shock", Zone::Library);
    let black = put(&mut game, P, "Walking Corpse", Zone::Library);
    cast_named(&mut game, "Sarkhan's Dragonfire", Some(Target::Player(Q)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: black });
    act(&mut game, Action::SelectLibrary { card: red });
    settle(&mut game);
    assert_eq!(game.object_view(red).zone, Zone::Hand);
    assert_eq!(game.object_view(black).zone, Zone::Library);
}

#[test]
fn sarkhans_unsealing_dispatches_one_targeted_and_one_large_creature_spell_trigger() {
    let mut game = scenario(P);
    enters(&mut game, "Sarkhan's Unsealing");
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Hill Giant", None);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 20);
    cast_named(&mut game, "Colossal Dreadmaw", None);
    choose_target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 16);
    cast_named(&mut game, "Inferno Hellion", None);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 12);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
}

#[test]
fn sarkhans_whelp_uses_its_own_sarkhan_activation_and_independent_target() {
    let mut game = scenario(P);
    let whelp = enters(&mut game, "Sarkhan's Whelp");
    let source = enters(&mut game, "Sarkhan, Fireblood");
    put(&mut game, P, "Forest", Zone::Hand);
    activate(&mut game, source, 0, None);
    choose_target(&mut game, Target::Player(Q));
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert!(game.keywords(whelp).contains(Keywords::FLYING));
    pass_pair(&mut game);
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
}

#[test]
fn sarkhan_dragonsoul_hits_opponents_and_creatures_targets_walkers_and_searches_for_dragons() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Sarkhan, Dragonsoul");
    let foe = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, Q, "Karn, the Great Creator", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Library);
    let wrong = put(&mut game, P, "Bear Cub", Zone::Library);

    let mut plus = game.clone();
    activate(&mut plus, source, 0, None);
    settle(&mut plus);
    assert_eq!(plus.state.players[Q.index()].life, 19);
    assert_eq!(plus.object_view(foe).damage, 1);
    assert_eq!(plus.object_view(own).damage, 0);
    assert_eq!(plus.counter_count(walker, CounterKind::Loyalty), 5);

    let mut minus = game.clone();
    activate(&mut minus, source, 1, Some(Target::Card(walker)));
    settle(&mut minus);
    assert_eq!(minus.counter_count(walker, CounterKind::Loyalty), 1);

    game.add_counter(source, CounterKind::Loyalty, 5);
    activate(&mut game, source, 2, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: dragon });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
}

#[test]
fn sarkhan_fireblood_rummages_produces_dragon_only_mana_and_creates_four_dragons() {
    let mut game = scenario(P);
    let source = enters(&mut game, "Sarkhan, Fireblood");
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let dragon = put(&mut game, P, "Dragon Egg", Zone::Hand);
    let goblin = put(&mut game, P, "Goblin Motivator", Zone::Hand);
    let mut rummage = game.clone();
    activate(&mut rummage, source, 0, None);
    pass_pair(&mut rummage);
    let accept = Action::ChooseOptional { accept: true };
    if rummage.legal_actions().contains(&accept) {
        act(&mut rummage, accept);
    }
    let object = rummage.object_ref(discard);
    choose(&mut rummage, |action| {
        matches!(action,
            Action::Discard { card } if *card == discard
        ) || matches!(action, Action::ChooseHandCard { object: Some(r) } if *r == object)
    });
    settle(&mut rummage);
    assert_eq!(rummage.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(rummage.state.players[P.index()].cards_drawn_this_turn, 1);

    let mut mana = game.clone();
    mana.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    activate(&mut mana, source, 1, None);
    pass_pair(&mut mana);
    act(
        &mut mana,
        Action::ChooseMana {
            production: [0, 0, 0, 1, 1, 0],
        },
    );
    settle(&mut mana);
    reject(&mut mana, Action::AnnounceCast { card: goblin });
    assert!(
        mana.legal_actions()
            .contains(&Action::AnnounceCast { card: dragon })
    );

    game.add_counter(source, CounterKind::Loyalty, 5);
    activate(&mut game, source, 2, None);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 4);
    assert!(tokens.iter().all(|&card| stats(&game, card) == (5, 5)
        && game.has_subtype(card, "Dragon")
        && game.keywords(card).contains(Keywords::FLYING)));
}

#[test]
fn trumpet_blast_affects_opposing_attackers_and_retains_its_resolved_cohort() {
    let mut game = scenario(Q);
    let attacker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Trumpet Blast", Zone::Hand);
    attackers(&mut game, attacker);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(P));
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (4, 2));
    assert_eq!(stats(&game, idle), (2, 2));
    let exact = game.object_ref(attacker);
    game.remove_from_combat(attacker, exact);
    assert_eq!(stats(&game, attacker), (4, 2));
}
