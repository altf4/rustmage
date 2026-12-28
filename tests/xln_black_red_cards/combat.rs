use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const PIRATE: Card = Card::from_catalogue_id(17203);
const TREASURE: Card = Card::from_catalogue_id(5302);

fn cast_named(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, player, name, Zone::Hand);
    cast(game, id, target);
    id
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn announce_ability(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn pay_if_requested(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn start_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
}

fn declare(game: &mut Game, attackers: &[CardId]) {
    start_combat(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn resolve_combat_triggers(game: &mut Game) {
    for _ in 0..24 {
        if game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.resolving.is_none()
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    panic!("combat triggers did not finish");
}

fn tokens(game: &Game, player: Player, definition: Card) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == definition)
        .collect()
}

#[test]
fn paladin_flashes_in_with_counters_for_actual_deaths() {
    let mut game = scenario(Q);
    let own = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    for victim in [own, other] {
        cast_named(&mut game, Q, "Shock", Some(Target::Card(victim)));
        settle(&mut game);
    }
    act(&mut game, Action::Pass);
    let paladin = cast_named(&mut game, P, "Bloodcrazed Paladin", None);
    settle(&mut game);
    assert_eq!(game.state.active, Q);
    assert_eq!(game.counter_count(paladin, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, paladin), (3, 3));
}

#[test]
fn horncrest_requires_company_to_attack_or_block() {
    let mut game = scenario(P);
    let horncrest = put(&mut game, P, "Bonded Horncrest", Zone::Battlefield);
    let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    start_combat(&mut game);
    act(&mut game, Action::Attack { card: horncrest });
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: friend });
    act(&mut game, Action::FinishAttackers);

    let mut game = scenario(Q);
    let attacks = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let horncrest = put(&mut game, P, "Bonded Horncrest", Zone::Battlefield);
    let friend = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    declare(&mut game, &[attacks]);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: horncrest,
            attacker: attacks,
        },
    );
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: friend,
            attacker: attacks,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn avatar_can_damage_an_own_walker_and_an_optional_creature() {
    for include_creature in [false, true] {
        let mut game = scenario(P);
        let walker = put(
            &mut game,
            P,
            "Chandra, Novice Pyromancer",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 5);
        let creature = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
        cast_named(&mut game, P, "Burning Sun's Avatar", None);
        pass_pair(&mut game);
        select(&mut game, Target::Card(walker));
        if include_creature {
            select(&mut game, Target::Card(creature));
        }
        finish_targets(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
        assert_eq!(
            game.object_view(creature).damage,
            if include_creature { 3 } else { 0 }
        );
    }
}

#[test]
fn lannery_makes_treasure_on_attack_and_uses_its_actual_sacrifice() {
    let mut game = scenario(P);
    let captain = cast_named(&mut game, P, "Captain Lannery Storm", None);
    settle(&mut game);
    assert!(game.keywords(captain).contains(Keywords::HASTE));
    declare(&mut game, &[captain]);
    resolve_combat_triggers(&mut game);
    let [treasure] = tokens(&game, P, TREASURE)[..] else {
        panic!("one Treasure")
    };
    assert_eq!(stats(&game, captain), (2, 2));
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
            if *card == treasure && *production == [0, 0, 0, 1, 0, 0])
    });
    pay_if_requested(&mut game);
    resolve_combat_triggers(&mut game);
    assert!(tokens(&game, P, TREASURE).is_empty());
    assert_eq!(stats(&game, captain), (3, 2));
}

#[test]
fn crew_steals_an_opposing_creature_at_sorcery_speed_and_unlocks_it() {
    let mut game = scenario(P);
    let crew = put(&mut game, P, "Captivating Crew", Zone::Battlefield);
    let ours = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[theirs as usize].tapped = true;
    act(&mut game, announce_ability(crew));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    select(&mut game, Target::Card(theirs));
    finish_targets(&mut game);
    pay_if_requested(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(theirs).controller, P);
    assert!(!game.object_view(theirs).tapped);
    assert!(game.keywords(theirs).contains(Keywords::HASTE));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.object_view(theirs).controller, Q);
}

#[test]
fn castaways_can_attack_only_with_an_artifact_its_controller_controls() {
    for has_artifact in [false, true] {
        let mut game = scenario(P);
        let castaways = put(&mut game, P, "Desperate Castaways", Zone::Battlefield);
        put(
            &mut game,
            if has_artifact { P } else { Q },
            "Arcane Signet",
            Zone::Battlefield,
        );
        start_combat(&mut game);
        let attack = Action::Attack { card: castaways };
        if has_artifact {
            act(&mut game, attack);
        } else {
            reject(&mut game, attack);
        }
    }
}

#[test]
fn stampede_pumps_current_attackers_and_grants_own_idle_dinosaurs_trample() {
    let mut game = scenario(Q);
    let attacker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, P, "Frenzied Raptor", Zone::Battlefield);
    let lands = [(); 3].map(|()| put(&mut game, P, "Mountain", Zone::Battlefield));
    declare(&mut game, &[attacker]);
    act(&mut game, Action::Pass);
    for card in lands {
        act(&mut game, Action::TapMana { card });
    }
    cast_named(&mut game, P, "Dinosaur Stampede", None);
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (4, 2));
    assert!(!game.keywords(attacker).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, idle), (4, 2));
    assert!(game.keywords(idle).contains(Keywords::TRAMPLE));
}

#[test]
fn fathom_captain_pays_for_its_distinct_menace_pirate_only_with_nontoken_company() {
    for nontoken in [false, true] {
        let mut game = scenario(P);
        let captain = put(&mut game, P, "Fathom Fleet Captain", Zone::Battlefield);
        let existing = spawn(&mut game, P, PIRATE, Zone::Battlefield);
        if nontoken {
            put(&mut game, P, "Wily Goblin", Zone::Battlefield);
        }
        let sources = [
            put(&mut game, P, "Forest", Zone::Battlefield),
            put(&mut game, P, "Forest", Zone::Battlefield),
        ];
        declare(&mut game, &[captain]);
        if nontoken {
            pass_pair(&mut game);
            let mut declined = game.clone();
            act(&mut declined, Action::DeclineResolutionMana);
            assert_eq!(tokens(&declined, P, PIRATE), [existing]);
            for land in sources {
                act(&mut game, Action::TapMana { card: land });
            }
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        }
        let pirates = tokens(&game, P, PIRATE);
        assert_eq!(pirates.len(), if nontoken { 2 } else { 1 });
        if nontoken {
            let new = pirates.into_iter().find(|&id| id != existing).unwrap();
            assert_eq!(stats(&game, new), (2, 2));
            assert!(game.keywords(new).contains(Keywords::MENACE));
        }
    }
}

#[test]
fn spurring_uses_the_live_controlled_huatli_planeswalker() {
    for own in [false, true] {
        let mut game = scenario(P);
        let owner = if own { P } else { Q };
        let huatli = put(
            &mut game,
            owner,
            "Huatli, Radiant Champion",
            Zone::Battlefield,
        );
        game.add_counter(huatli, CounterKind::Loyalty, 3);
        let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        cast_named(
            &mut game,
            P,
            "Huatli's Spurring",
            Some(Target::Card(creature)),
        );
        settle(&mut game);
        assert_eq!(stats(&game, creature), (if own { 6 } else { 4 }, 2));
    }
}

#[test]
fn lightning_rig_crew_untaps_after_its_controllers_pirate_spell() {
    let mut game = scenario(P);
    let crew = put(&mut game, P, "Lightning-Rig Crew", Zone::Battlefield);
    act(&mut game, announce_ability(crew));
    pay_if_requested(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert!(game.object_view(crew).tapped);
    cast_named(&mut game, P, "Bear Cub", None);
    settle(&mut game);
    assert!(game.object_view(crew).tapped);
    cast_named(&mut game, P, "Wily Goblin", None);
    settle(&mut game);
    assert!(!game.object_view(crew).tapped);
}

#[test]
fn lurking_chupacabra_uses_actual_friendly_explore_with_an_opposing_target() {
    let mut game = scenario(P);
    put(&mut game, P, "Lurking Chupacabra", Zone::Battlefield);
    let explorer = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    put(&mut game, P, "Forest", Zone::Library);
    cast_named(
        &mut game,
        P,
        "Enter the Unknown",
        Some(Target::Card(explorer)),
    );
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(explorer),
        },
    );
    select(&mut game, Target::Card(foe));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, foe), (4, 4));
    assert_eq!(stats(&game, explorer), (2, 2));
}

#[test]
fn otepec_reduces_the_dinosaur_spell_and_can_grant_a_dinosaur_haste() {
    let mut game = scenario(P);
    let huntmaster = put(&mut game, P, "Otepec Huntmaster", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 2, 0, 0];
    let dinosaur = cast_named(&mut game, P, "Frenzied Raptor", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert!(!game.keywords(dinosaur).contains(Keywords::HASTE));
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    act(&mut game, announce_ability(huntmaster));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    select(&mut game, Target::Card(dinosaur));
    finish_targets(&mut game);
    pay_if_requested(&mut game);
    settle(&mut game);
    assert!(game.keywords(dinosaur).contains(Keywords::HASTE));
}

#[test]
fn rigging_runner_uses_actual_raid_history_on_entry() {
    for attacked in [false, true] {
        let mut game = scenario(P);
        let land = put(&mut game, P, "Mountain", Zone::Battlefield);
        if attacked {
            let companion = put(&mut game, P, "Bear Cub", Zone::Battlefield);
            declare(&mut game, &[companion]);
            game.begin_step(Step::Main2);
            game.give_priority();
        }
        game.state.players[P.index()].mana = [0; 6];
        act(&mut game, Action::TapMana { card: land });
        let runner = cast_named(&mut game, P, "Rigging Runner", None);
        settle(&mut game);
        assert_eq!(
            game.counter_count(runner, CounterKind::PlusOne),
            u64::from(attacked)
        );
        assert!(game.keywords(runner).contains(Keywords::FIRST_STRIKE));
    }
}

#[test]
fn seeker_drains_once_for_each_declared_friendly_vampire() {
    let mut game = scenario(P);
    let seeker = put(&mut game, P, "Sanctum Seeker", Zone::Battlefield);
    let vampire = put(&mut game, P, "Dusk Legion Zealot", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    declare(&mut game, &[seeker, vampire, bear]);
    resolve_combat_triggers(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn skinshifter_copies_another_nonlegendary_attacker_through_cleanup() {
    let mut game = scenario(P);
    let skin = put(&mut game, P, "Tilonalli's Skinshifter", Zone::Battlefield);
    let donor = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let idle = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    declare(&mut game, &[skin, donor]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(skin),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    select(&mut game, Target::Card(donor));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, skin), (6, 6));
    assert!(game.keywords(skin).contains(Keywords::TRAMPLE));
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attacker| attacker.card == skin)
    );
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, skin), (0, 1));
}

#[test]
fn trove_creates_a_treasure_and_requires_one_opposing_attack() {
    let mut game = scenario(P);
    cast_named(&mut game, P, "Trove of Temptation", None);
    settle(&mut game);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(tokens(&game, P, TREASURE).len(), 1);

    let mut game = scenario(Q);
    put(&mut game, P, "Trove of Temptation", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    start_combat(&mut game);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: opposing });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn conquistador_causes_life_loss_before_combat_damage() {
    let mut game = scenario(P);
    let vampire = put(&mut game, P, "Vicious Conquistador", Zone::Battlefield);
    declare(&mut game, &[vampire]);
    resolve_combat_triggers(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.state.players[P.index()].life, 20);
}
