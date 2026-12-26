//! Printed black and red Core Set 2020 rules through ordinary play.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter(game: &mut Game, card: &str) -> CardId {
    let id = put(game, P, card, Zone::Hand);
    cast(game, id, None);
    pass_pair(game);
    assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    id
}

fn begin_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, chosen: Option<Target>) {
    begin_activation(game, card, ability);
    if let Some(chosen) = chosen {
        target(game, chosen);
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    pay_if_needed(game);
}

fn choose_graveyard_return(game: &mut Game, id: CardId) {
    let object = game.object_ref(id);
    act(game, Action::SelectGraveyardReturn { object });
}

#[test]
fn blood_for_bones_can_return_its_paid_sacrifice_and_requires_a_distinct_second_card() {
    let mut game = scenario(P);
    let fodder = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let same_name = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Blood for Bones", Zone::Hand);
    let mut blocked = game.clone();
    put(&mut blocked, Q, "Grafdigger's Cage", Zone::Battlefield);
    for (branch, first_zone) in [
        (&mut game, Zone::Battlefield),
        (&mut blocked, Zone::Graveyard),
    ] {
        act(branch, Action::AnnounceCast { card: spell });
        let illegal = branch.object_ref(enemy);
        reject(branch, Action::ChooseAdditionalCost { object: illegal });
        let battlefield = branch.object_ref(fodder);
        act(
            branch,
            Action::ChooseAdditionalCost {
                object: battlefield,
            },
        );
        pay_if_needed(branch);
        assert_eq!(branch.object_view(fodder).zone, Zone::Graveyard);
        assert!(branch.state.stack.last().unwrap().targets.is_empty());
        assert_ne!(branch.object_ref(fodder), battlefield);
        pass_pair(branch);
        reject(branch, Action::FinishGraveyardReturn);
        choose_graveyard_return(branch, fodder);
        assert_eq!(branch.object_view(fodder).zone, first_zone);
        for excluded in [fodder, foreign] {
            let object = branch.object_ref(excluded);
            reject(branch, Action::SelectGraveyardReturn { object });
        }
        reject(branch, Action::FinishGraveyardReturn);
        choose_graveyard_return(branch, same_name);
        assert_eq!(branch.object_view(same_name).zone, Zone::Hand);
        assert_eq!(branch.object_view(foreign).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn cavalier_of_night_targets_on_sacrifice_then_reanimates_an_eligible_card_when_it_dies() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let expensive = put(&mut game, P, "Shivan Dragon", Zone::Graveyard);
    let enemy_dead = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let murder = put(&mut game, P, "Murder", Zone::Hand);
    let cavalier = enter(&mut game, "Cavalier of Night");
    assert!(game.keywords(cavalier).contains(Keywords::LIFELINK));
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    let source = game.object_ref(cavalier);
    reject(&mut game, Action::Sacrifice { object: source });
    let sacrifice = game.object_ref(ally);
    act(&mut game, Action::Sacrifice { object: sacrifice });
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert!(game.on_battlefield(victim));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(cavalier),
        },
    );
    target(&mut game, Target::Card(victim));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

    cast(&mut game, murder, Some(Target::Card(cavalier)));
    pass_pair(&mut game);
    for id in [expensive, enemy_dead, cavalier] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    target(&mut game, Target::Card(ally));
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Battlefield);
    assert!(!game.object_view(ally).tapped);
    assert_eq!(game.object_view(cavalier).zone, Zone::Graveyard);
}

#[test]
fn mask_creates_a_red_elemental_then_the_equipped_creature_pays_and_deals_damage() {
    let mut game = scenario(P);
    let green = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let shielded_green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let shielded_red = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[shielded_green as usize].gained_keywords = Keywords::PROTECTION_GREEN;
    game.state.objects[shielded_red as usize].gained_keywords = Keywords::PROTECTION_RED;
    let mask = enter(&mut game, "Mask of Immolation");
    settle(&mut game);
    let elemental = game.object_view(mask).attached_to.unwrap();
    assert_eq!(
        game.object_view(elemental.card).card,
        Card::from_catalogue_id(10915)
    );
    assert_eq!(stats(&game, elemental.card), (1, 1));
    assert!(game.has_subtype(elemental.card, "Elemental"));
    assert_eq!(game.object_view(elemental.card).colors, 8);

    let exact = game.object_ref(mask);
    let equip = game
        .legal_actions()
        .into_iter()
        .find_map(|action| match action {
            Action::AnnounceActivate { card, ability, .. } if card == mask => Some(ability),
            _ => None,
        })
        .expect("equip activation");
    activate(&mut game, mask, equip, Some(Target::Card(green)));
    settle(&mut game);
    assert_eq!(
        game.object_view(mask).attached_to,
        Some(game.object_ref(green))
    );
    let granted = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action,
            Action::AnnounceAttachedAbility { grantor, .. } if *grantor == exact)
        })
        .expect("equipped creature's sacrifice ability");
    act(&mut game, granted);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(shielded_green),
        },
    );
    target(&mut game, Target::Card(shielded_red));
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(green).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.last().unwrap().source.unwrap().id, green);
    settle(&mut game);
    assert_eq!(game.object_view(shielded_red).damage, 1);
    assert_eq!(game.object_view(mask).zone, Zone::Battlefield);
    assert_eq!(game.object_view(elemental.card).zone, Zone::Battlefield);
}

#[test]
fn leyline_of_combustion_starts_in_play_and_triggers_on_an_opposing_effect_targeting_it() {
    let leyline_card = Card::from_name("Leyline of Combustion").unwrap();
    let mut deck = vec![Card::Forest; 6];
    deck.push(leyline_card);
    let mut opening = Game::new(Config {
        decks: [deck, vec![Card::Forest; 7]],
        seed: 20261023,
        starting_player: P,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    act(&mut opening, Action::Keep);
    act(&mut opening, Action::Keep);
    let leyline = opening
        .legal_actions()
        .into_iter()
        .find_map(|action| match action {
            Action::BeginOnBattlefield { object } => Some(object),
            _ => None,
        })
        .expect("Leyline opening-hand choice");
    act(&mut opening, Action::BeginOnBattlefield { object: leyline });
    act(&mut opening, Action::FinishOpeningHand);
    act(&mut opening, Action::FinishOpeningHand);
    assert_eq!(opening.object_view(leyline.card).zone, Zone::Battlefield);
    assert!(opening.state.stack.is_empty());

    let mut game = scenario(Q);
    let leyline = put(&mut game, P, "Leyline of Combustion", Zone::Battlefield);
    let destroy = put(&mut game, Q, "Disenchant", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(leyline)));
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert!(game.on_battlefield(leyline));
    settle(&mut game);
    assert_eq!(game.object_view(leyline).zone, Zone::Graveyard);
}

#[test]
fn thunderkin_awakener_reanimates_an_elemental_below_its_toughness_attacking_another_defender() {
    let mut game = scenario(P);
    let lower = put(&mut game, P, "Brushfire Elemental", Zone::Graveyard);
    let equal = put(&mut game, P, "Flamebraider", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Brushfire Elemental", Zone::Graveyard);
    let walker = put(
        &mut game,
        Q,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let source = enter(&mut game, "Thunderkin Awakener");
    assert!(game.keywords(source).contains(Keywords::HASTE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    for id in [equal, foreign] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    target(&mut game, Target::Card(lower));
    pass_pair(&mut game);
    let defender = CombatDefender::Planeswalker(game.object_ref(walker));
    act(&mut game, Action::ChooseEntryAttackingDefender { defender });
    assert!(game.object_view(lower).tapped);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attack| { attack.card == lower && attack.defender == Some(defender) })
    );
    assert_eq!(game.declared_attackers_this_turn(P), 1);
    let returned = game.object_ref(lower);
    assert_eq!(game.observe(P).delayed_sacrifices[0].tokens, [returned]);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(lower).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn chandra_acolytes_three_loyalty_abilities_use_red_walkers_exact_tokens_and_paid_recasts() {
    let mut game = scenario(P);
    let multicolor = put(&mut game, P, "Quintorius Kand", Zone::Battlefield);
    let nonred = put(
        &mut game,
        P,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    let opposing = put(&mut game, Q, "Chandra, Dressed to Kill", Zone::Battlefield);
    for id in [multicolor, nonred, opposing] {
        game.add_counter(id, CounterKind::Loyalty, 4);
    }
    let shock = put(&mut game, P, "Shock", Zone::Graveyard);
    let chandra = enter(&mut game, "Chandra, Acolyte of Flame");
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 4);

    let mut counters = game.clone();
    activate(&mut counters, chandra, 0, None);
    settle(&mut counters);
    for (id, count) in [(chandra, 5), (multicolor, 5), (nonred, 4), (opposing, 4)] {
        assert_eq!(counters.counter_count(id, CounterKind::Loyalty), count);
    }

    let mut tokens = game.clone();
    activate(&mut tokens, chandra, 1, None);
    settle(&mut tokens);
    let cohort: Vec<_> = tokens.controlled_token_ids(P).collect();
    assert_eq!(cohort.len(), 2);
    for &id in &cohort {
        assert_eq!(tokens.object_view(id).card, Card::from_catalogue_id(10915));
        assert_eq!(stats(&tokens, id), (1, 1));
        assert!(tokens.keywords(id).contains(Keywords::HASTE));
    }
    tokens.begin_step(Step::End);
    tokens.prepare_triggers();
    settle(&mut tokens);
    assert!(tokens.controlled_token_ids(P).next().is_none());
    assert!(cohort.into_iter().all(|id| !tokens.on_battlefield(id)));

    activate(&mut game, chandra, 2, Some(Target::Card(shock)));
    pass_pair(&mut game);
    let object = game.object_ref(shock);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    target(&mut game, Target::Player(Q));
    pay_if_needed(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 2);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
}

#[test]
fn chandra_awakened_inferno_is_uncounterable_and_uses_the_emblems_own_upkeep() {
    let mut game = scenario(P);
    let chandra = put(&mut game, P, "Chandra, Awakened Inferno", Zone::Hand);
    let cancel = put(&mut game, Q, "Cancel", Zone::Hand);
    cast(&mut game, chandra, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(chandra)));
    settle(&mut game);
    assert_eq!(game.object_view(chandra).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 6);

    let elemental = put(&mut game, Q, "Brushfire Elemental", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let removal = put(&mut game, P, "Murder", Zone::Hand);
    let mut sweep = game.clone();
    activate(&mut sweep, chandra, 1, None);
    settle(&mut sweep);
    assert!(sweep.on_battlefield(elemental));
    assert_eq!(sweep.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(sweep.state.players[Q.index()].life, 20);

    let mut variable = game.clone();
    begin_activation(&mut variable, chandra, 2);
    act(
        &mut variable,
        Action::ChooseSourceCounterAmount { amount: 2 },
    );
    target(&mut variable, Target::Card(giant));
    pay_if_needed(&mut variable);
    settle(&mut variable);
    assert_eq!(variable.counter_count(chandra, CounterKind::Loyalty), 4);
    assert_eq!(variable.object_view(giant).damage, 2);
    cast(&mut variable, removal, Some(Target::Card(giant)));
    settle(&mut variable);
    assert_eq!(variable.object_view(giant).zone, Zone::Exile);

    activate(&mut game, chandra, 0, None);
    settle(&mut game);
    let emblem = game
        .observe(Q)
        .objects
        .into_iter()
        .find(|object| object.card == Card::from_catalogue_id(10916))
        .expect("Chandra emblem");
    assert_eq!(emblem.zone, Zone::Command);
    assert_eq!((emblem.owner, emblem.controller), (Q, Q));
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 20);
    game.state.active = Q;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn regulator_pays_for_a_chandra_activation_copy_and_filters_its_discard_cost() {
    let mut game = scenario(P);
    let regulator = enter(&mut game, "Chandra's Regulator");
    let chandra = enter(&mut game, "Chandra, Novice Pyromancer");
    let non_chandra = put(&mut game, P, "Quintorius Kand", Zone::Battlefield);
    game.add_counter(non_chandra, CounterKind::Loyalty, 4);
    let land = put(&mut game, P, "Mountain", Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Hand);

    let mut other = game.clone();
    activate(&mut other, non_chandra, 0, None);
    assert_eq!(other.state.stack.len(), 1);

    let mut loot = game.clone();
    begin_activation(&mut loot, regulator, 0);
    let object = loot.object_ref(forest);
    reject(&mut loot, Action::ChooseAdditionalCost { object });
    let object = loot.object_ref(land);
    act(&mut loot, Action::ChooseAdditionalCost { object });
    pay_if_needed(&mut loot);
    settle(&mut loot);
    assert_eq!(loot.object_view(land).zone, Zone::Graveyard);
    assert_eq!(loot.object_view(forest).zone, Zone::Hand);
    assert!(loot.object_view(regulator).tapped);
    assert_eq!(loot.state.players[P.index()].cards_drawn_this_turn, 1);

    activate(&mut game, chandra, 2, Some(Target::Player(Q)));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.state.players[Q.index()].life, 18);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn chandras_embercat_mana_pays_for_an_elemental_or_chandra_spell() {
    let mut game = scenario(P);
    let cat = put(&mut game, P, "Chandra's Embercat", Zone::Battlefield);
    let elemental = put(&mut game, P, "Chandra's Spitfire", Zone::Hand);
    let walker = put(&mut game, P, "Chandra, Novice Pyromancer", Zone::Hand);
    let artifact = put(&mut game, P, "Chandra's Regulator", Zone::Hand);
    let ordinary = put(&mut game, P, "Shock", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == cat),
    );
    assert!(game.object_view(cat).tapped);
    for id in [ordinary, artifact] {
        reject(&mut game, Action::AnnounceCast { card: id });
    }
    for id in [elemental, walker] {
        let mut branch = game.clone();
        cast(&mut branch, id, None);
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn chandras_flame_wave_damages_the_target_player_and_their_creatures_before_the_required_search() {
    let mut game = scenario(P);
    let ours = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[theirs as usize].gained_keywords = Keywords::HEXPROOF;
    let walker = put(&mut game, P, "Chandra, Flame's Fury", Zone::Graveyard);
    let instead = put(&mut game, P, "Chandra, Novice Pyromancer", Zone::Graveyard);
    let spell = put(&mut game, P, "Chandra's Flame Wave", Zone::Hand);
    let library = game.state.players[P.index()].library.clone();
    cast(&mut game, spell, Some(Target::Player(Q)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(theirs).zone, Zone::Battlefield);
    assert_eq!(game.object_view(theirs).damage, 2);
    assert_eq!(game.object_view(ours).damage, 0);
    reject(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: false,
        },
    );
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: instead });
    act(&mut game, Action::ChooseSearch { card: walker });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
    assert!(game.on_battlefield(ours));
    assert_eq!(game.object_view(walker).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].library, library);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(walker))
    );
}

#[test]
fn chandras_outrage_damages_the_live_controller_and_loses_both_effects_with_the_target() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut game, P, "Chandra's Outrage", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));

    let mut opposing = game.clone();
    settle(&mut opposing);
    assert_eq!(opposing.object_view(victim).damage, 4);
    assert_eq!(opposing.state.players[P.index()].life, 20);
    assert_eq!(opposing.state.players[Q.index()].life, 18);

    let mut stale = game.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(victim).damage, 0);
    assert_eq!(stale.state.players[P.index()].life, 20);
    assert_eq!(stale.state.players[Q.index()].life, 20);

    game.change_controller(game.object_ref(victim), P);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 4);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn chandras_spitfire_counts_noncombat_damage_events_to_the_opponent() {
    let mut game = scenario(P);
    let spitfire = put(&mut game, P, "Chandra's Spitfire", Zone::Battlefield);
    assert!(game.keywords(spitfire).contains(Keywords::FLYING));
    for (player, power) in [(P, 1), (Q, 4), (Q, 7)] {
        let shock = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(player)));
        settle(&mut game);
        assert_eq!(stats(&game, spitfire), (power, 3));
    }
}

#[test]
fn chandra_novice_pyromancer_boosts_only_own_elementals_and_adds_mana_via_the_stack() {
    let mut game = scenario(P);
    let elemental = put(&mut game, P, "Brushfire Elemental", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Brushfire Elemental", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let chandra = enter(&mut game, "Chandra, Novice Pyromancer");
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 5);
    let mut boosted = game.clone();
    activate(&mut boosted, chandra, 0, None);
    settle(&mut boosted);
    assert_eq!(stats(&boosted, elemental), (3, 1));
    assert_eq!(stats(&boosted, opposing), (1, 1));
    assert_eq!(stats(&boosted, other), (2, 2));
    assert_eq!(boosted.counter_count(chandra, CounterKind::Loyalty), 6);

    let red = game.state.players[P.index()].mana[3];
    activate(&mut game, chandra, 1, None);
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 4);
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::ActivatedAbility { ability: 1 }
    );
    assert_eq!(game.state.players[P.index()].mana[3], red);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana[3], red + 2);
}

#[test]
fn chandra_flames_fury_loyalty_abilities_separate_targets_from_damage_recipients() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let protected = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::HEXPROOF;
    let chandra = enter(&mut game, "Chandra, Flame's Fury");
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), 4);

    let mut plus = game.clone();
    activate(&mut plus, chandra, 0, Some(Target::Player(Q)));
    settle(&mut plus);
    assert_eq!(plus.counter_count(chandra, CounterKind::Loyalty), 5);
    assert_eq!(plus.state.players[Q.index()].life, 18);

    let mut split = game.clone();
    activate(&mut split, chandra, 1, Some(Target::Card(foe)));
    settle(&mut split);
    assert_eq!(split.counter_count(chandra, CounterKind::Loyalty), 2);
    assert_eq!(split.object_view(foe).damage, 4);
    assert_eq!(split.state.players[P.index()].life, 20);
    assert_eq!(split.state.players[Q.index()].life, 18);

    game.add_counter(chandra, CounterKind::Loyalty, 4);
    activate(&mut game, chandra, 2, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 10);
    assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(game.object_view(protected).zone, Zone::Graveyard);
    assert!(game.on_battlefield(own));
}

#[test]
fn repeated_reverberation_copies_the_next_spell_twice_with_independent_targets() {
    let mut game = scenario(P);
    let reverberation = put(&mut game, P, "Repeated Reverberation", Zone::Hand);
    let original = put(&mut game, P, "Shock", Zone::Hand);
    let later = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, reverberation, None);
    settle(&mut game);
    cast(&mut game, original, Some(Target::Player(Q)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[Q.index()].life, 16);

    cast(&mut game, later, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[Q.index()].life, 14);
}
