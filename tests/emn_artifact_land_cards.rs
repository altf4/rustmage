//! Eldritch Moon artifacts, lands, and the melded Township in play.
use crate::support::*;
use rustmage::Card;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const HORROR: Card = Card::from_catalogue_id(15992);
const SAMPLED_ZOMBIE: Card = Card::from_catalogue_id(18020);

fn card(game: &mut Game, player: Player, name: &str, zone: Zone) -> CardId {
    spawn(game, player, Card::from_name(name).unwrap(), zone)
}

fn activate(game: &mut Game, source: CardId, ability: u16, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(card) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    for &id in attackers {
        act(game, Action::Attack { card: id });
    }
    act(game, Action::FinishAttackers);
}

fn stats(game: &Game, card: CardId) -> (i128, i128) {
    let view = game.object_view(card);
    (view.power, view.toughness)
}

#[test]
fn sanitarium_draws_both_cards_before_private_discard_choices() {
    let mut game = scenario(P);
    let land = card(&mut game, P, "Geier Reach Sanitarium", Zone::Battlefield);
    let old = put(&mut game, P, "Forest", Zone::Hand);
    let other = put(&mut game, Q, "Plains", Zone::Hand);
    let drawn = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let drawn_by_opponent = put(&mut game, Q, "Hill Giant", Zone::Library);
    let mut mana = game.clone();
    let pool = mana.state.players[P.index()].mana[5];
    act(
        &mut mana,
        Action::ActivateMana {
            card: land,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(mana.state.players[P.index()].mana[5], pool + 1);

    activate(&mut game, land, 1, None);
    assert!(game.object_view(land).tapped);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(P));
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert_eq!(game.object_view(drawn_by_opponent).zone, Zone::Hand);
    let mut alternate = game.clone();
    act(&mut alternate, Action::Discard { card: old });
    act(&mut game, Action::Discard { card: drawn });
    assert_eq!(game.actor(), Some(Q));
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    let visible = game.observe(Q);
    let mut alternate_view = alternate.observe(Q);
    alternate_view.revision = visible.revision;
    assert_eq!(
        serde_json::to_value(visible).unwrap(),
        serde_json::to_value(alternate_view).unwrap()
    );
    act(
        &mut game,
        Action::Discard {
            card: drawn_by_opponent,
        },
    );
    settle(&mut game);
    for id in [drawn, drawn_by_opponent] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for id in [old, other] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
}

fn meld(game: &mut Game, land: CardId, garrison: CardId) {
    activate(game, land, 2, None);
    pass_pair(game);
    let choose_partner = Action::ChooseEffectObject {
        object: game.object_ref(garrison),
    };
    if game.legal_actions().contains(&choose_partner) {
        act(game, choose_partner);
    }
    settle(game);
}

#[test]
fn battlements_grants_haste_and_melds_only_with_the_owned_garrison() {
    let mut game = scenario(P);
    let land = card(&mut game, P, "Hanweir Battlements", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    cast(&mut game, bear, None);
    settle(&mut game);

    let mut hasty = game.clone();
    activate(&mut hasty, land, 1, Some(bear));
    settle(&mut hasty);
    assert!(hasty.keywords(bear).contains(Keywords::HASTE));
    attack(&mut hasty, &[bear]);
    assert_eq!(hasty.state.attackers[0].card, bear);

    let mut stolen = game.clone();
    let foreign = card(&mut stolen, Q, "Hanweir Garrison", Zone::Battlefield);
    let object = stolen.object_ref(foreign);
    stolen.change_controller(object, P);
    meld(&mut stolen, land, foreign);
    assert!(stolen.on_battlefield(land));
    assert!(stolen.on_battlefield(foreign));
    assert!(stolen.observe(P).melded_permanents.is_empty());

    let garrison = card(&mut game, P, "Hanweir Garrison", Zone::Battlefield);
    meld(&mut game, land, garrison);
    let view = game.observe(P);
    assert_eq!(view.melded_permanents.len(), 1);
    let township = game.object_view(view.melded_permanents[0].object.card);
    assert_eq!(township.name(), "Hanweir, the Writhing Township");
    assert_eq!((township.power, township.toughness), (7, 4));
    assert_eq!(township.zone, Zone::Battlefield);
    assert!(!township.tapped);
}

#[test]
fn township_attacks_with_two_tapped_eldrazi_horrors() {
    let mut game = scenario(P);
    let land = card(&mut game, P, "Hanweir Battlements", Zone::Battlefield);
    let garrison = card(&mut game, P, "Hanweir Garrison", Zone::Battlefield);
    meld(&mut game, land, garrison);
    let township = game.observe(P).melded_permanents[0].object.card;
    assert!(
        game.keywords(township)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    attack(&mut game, &[township]);
    settle(&mut game);
    let tokens: Vec<_> = game
        .controlled_token_ids(P)
        .filter(|&id| game.object_view(id).card == HORROR)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(game.state.attackers.len(), 3);
    for id in tokens {
        let horror = game.object_view(id);
        assert!(horror.tapped && horror.attacking);
        assert!(horror.has_subtype("Eldrazi") && horror.has_subtype("Horror"));
        assert_eq!((horror.power, horror.toughness, horror.colors), (3, 2, 0));
    }
}

#[test]
fn academy_can_reveal_an_opponents_discard_but_does_not_intercept_own_costs() {
    let mut game = scenario(P);
    let academy = card(&mut game, Q, "Nephalia Academy", Zone::Battlefield);
    let retained = put(&mut game, Q, "Plains", Zone::Hand);
    let secret = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    let rat = put(&mut game, P, "Burglar Rat", Zone::Hand);
    cast(&mut game, rat, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: secret });
    assert_eq!(game.actor(), Some(Q));
    assert!(game.observe(P).zone_replacement_choice.is_none());
    assert_eq!(game.object_view(secret).zone, Zone::Hand);
    assert!(game.observe(P).zone_reveals.is_empty());
    let mut declined = game.clone();
    act(
        &mut declined,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::DeclineDiscardToLibraryTop,
        },
    );
    settle(&mut declined);
    assert_eq!(declined.object_view(secret).zone, Zone::Graveyard);

    act(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::RevealDiscardToLibraryTop,
        },
    );
    assert_eq!(game.top_library_card(Q), Some(secret));
    assert_eq!(game.object_view(retained).zone, Zone::Hand);
    assert_eq!(game.observe(P).zone_reveals.len(), 1);
    settle(&mut game);
    assert!(game.on_battlefield(academy));

    let mut own = scenario(Q);
    card(&mut own, Q, "Nephalia Academy", Zone::Battlefield);
    let snake = card(&mut own, Q, "Noose Constrictor", Zone::Battlefield);
    let paid = put(&mut own, Q, "Forest", Zone::Hand);
    activate(&mut own, snake, 0, None);
    let object = own.object_ref(paid);
    act(&mut own, Action::ChooseAdditionalCost { object });
    if matches!(own.state.pending, Pending::PayCosts { .. }) {
        pay(&mut own);
    }
    assert!(own.observe(Q).zone_replacement_choice.is_none());
    assert_eq!(own.object_view(paid).zone, Zone::Graveyard);
    settle(&mut own);
    assert_eq!(stats(&own, snake), (3, 3));
}

#[test]
fn separator_makes_a_transforming_spirit_and_a_separately_sampled_zombie() {
    let mut game = scenario(P);
    let separator = card(&mut game, P, "Soul Separator", Zone::Battlefield);
    let captive = put(&mut game, P, "Ulvenwald Captive", Zone::Graveyard);
    activate(&mut game, separator, 0, Some(captive));
    assert_eq!(game.object_view(separator).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(captive).zone, Zone::Exile);
    let spirit = game
        .controlled_token_ids(P)
        .find(|&id| game.object_view(id).name() == "Ulvenwald Captive")
        .unwrap();
    let zombie = game
        .controlled_token_ids(P)
        .find(|&id| game.object_view(id).card == SAMPLED_ZOMBIE)
        .unwrap();
    assert_eq!(game.controlled_token_ids(P).count(), 2);
    assert_eq!(stats(&game, spirit), (1, 1));
    assert_eq!(stats(&game, zombie), (1, 2));
    assert_eq!(
        game.object_view(zombie).colors,
        1 << ChoiceColor::Black.index()
    );
    assert!(game.has_subtype(zombie, "Zombie"));
    assert!(!game.object_view(zombie).card.has_rules_abilities());
    assert!(game.has_subtype(spirit, "Spirit"));
    assert!(
        game.keywords(spirit)
            .contains(Keywords::FLYING.union(Keywords::DEFENDER))
    );

    activate(&mut game, spirit, 1, None);
    settle(&mut game);
    assert_eq!(game.object_view(spirit).name(), "Ulvenwald Abomination");
    assert!(game.has_subtype(spirit, "Spirit") && game.has_subtype(spirit, "Eldrazi"));
    assert!(game.keywords(spirit).contains(Keywords::FLYING));
    assert!(!game.keywords(spirit).contains(Keywords::DEFENDER));
    assert_eq!(stats(&game, spirit), (1, 1));
    assert_eq!(stats(&game, zombie), (1, 2));
}

#[test]
fn graft_skips_the_exact_bearers_untap_and_sacrifices_only_the_old_bearer() {
    let mut game = scenario(P);
    let graft = card(&mut game, P, "Stitcher's Graft", Zone::Battlefield);
    let former = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let next = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    activate(&mut game, graft, 0, Some(former));
    settle(&mut game);
    assert_eq!(stats(&game, former), (5, 5));
    attack(&mut game, &[former]);
    settle(&mut game);
    let exact = game.object_ref(former);
    assert_eq!(game.observe(P).next_controller_untap_locks, [exact]);
    game.finish_cleanup();
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
    assert!(game.object_view(former).tapped);
    assert!(game.observe(P).next_controller_untap_locks.is_empty());

    let mut wait = game.clone();
    wait.finish_cleanup();
    wait.finish_cleanup();
    assert!(!wait.object_view(former).tapped);

    game.begin_step(Step::Main1);
    game.state.players[P.index()].mana = [8; 6];
    let mut stolen = game.clone();
    stolen.change_controller(exact, Q);
    activate(&mut stolen, graft, 0, Some(next));
    settle(&mut stolen);
    assert!(stolen.on_battlefield(former));
    activate(&mut game, graft, 0, Some(next));
    settle(&mut game);
    assert_eq!(game.object_view(former).zone, Zone::Graveyard);
    assert_eq!(
        game.object_view(graft).attached_to,
        Some(game.object_ref(next))
    );
    assert_eq!(stats(&game, next), (5, 5));
}

#[test]
fn axe_demands_creature_combat_damage_from_its_actual_bearer() {
    for wearer_hits_creature in [false, true] {
        let mut game = scenario(P);
        let axe = card(&mut game, P, "Thirsting Axe", Zone::Battlefield);
        let wearer = put(&mut game, P, "Giant Spider", Zone::Battlefield);
        let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        activate(&mut game, axe, 0, Some(wearer));
        settle(&mut game);
        assert_eq!(stats(&game, wearer), (6, 4));
        attack(&mut game, &[wearer, other]);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: if wearer_hits_creature { wearer } else { other },
            },
        );
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
        assert!(game.on_battlefield(wearer));
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.on_battlefield(wearer), wearer_hits_creature);
        assert!(game.on_battlefield(other) && game.on_battlefield(axe));
    }
}
