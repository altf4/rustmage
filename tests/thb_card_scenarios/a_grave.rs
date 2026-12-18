//! Exact-object zone changes and private Aura or enchantment searches.
use super::a_auras::attach;
use super::a_constellation::{soldiers, target, tokens};
use super::a_creatures::passes;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn play(g: &mut Game, p: Player, name: &str) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    cast(g, card, None);
    passes(g);
    card
}

pub(super) fn murder(g: &mut Game, p: Player, id: CardId) {
    let kill = put(g, p, "Murder", Zone::Hand);
    cast(g, kill, Some(Target::Card(id)));
    passes(g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
}

#[test]
fn archon_chooses_a_grave_enchantment_before_deciding_whether_to_return_it() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p, "Dreadful Apathy", Zone::Graveyard);
    let body = put(&mut g, p, "Nyxborn Seaguard", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Indomitable Will", Zone::Graveyard);
    let source = play(&mut g, p, "Archon of Falling Stars");
    assert!(g.keywords(source).contains(Keywords::FLYING));
    murder(&mut g, p, source);
    for id in [foreign, source, own] {
        reject(&mut g, target(id));
    }
    reject(&mut g, Action::FinishTargets);
    for card in [aura, body] {
        let mut blocked = g.clone();
        aim(&mut blocked, Target::Card(card));
        // Both targets remain legal. Only the optional return becomes impossible.
        if card == aura {
            for id in [bearer, own] {
                blocked.move_object(id, Zone::Hand);
            }
        } else {
            put(
                &mut blocked,
                p.other(),
                "Kunoros, Hound of Athreos",
                Zone::Battlefield,
            );
        }
        passes(&mut blocked);
        reject(&mut blocked, Action::ChooseOptional { accept: true });
        assert_eq!(blocked.state.pending, Pending::Priority);
        assert_eq!(blocked.object_view(card).zone, Zone::Graveyard);
    }
    let mut creature = g.clone();
    aim(&mut creature, Target::Card(body));
    passes(&mut creature);
    branch(&mut creature, Action::ChooseOptional { accept: true });
    settle(&mut creature);
    assert!(creature.on_battlefield(body));
    aim(&mut g, Target::Card(aura));
    passes(&mut g);
    let mut declined = g.clone();
    branch(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(aura).zone, Zone::Graveyard);
    branch(&mut g, Action::ChooseOptional { accept: true });
    let object = g.object_ref(bearer);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
}

#[test]
fn evangel_sees_one_other_creature_with_two_auras_die_alongside_it() {
    let p = Player::P1;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let evangel = play(&mut g, p, "Dawn Evangel");
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let one = attach(&mut g, p, "Indomitable Will", victim);
    let two = attach(&mut g, p, "Dreadful Apathy", victim);
    let mut foreign = g.clone();
    for id in [one, two] {
        foreign.change_controller(foreign.object_ref(id), p.other());
    }
    play(&mut foreign, p, "Day of Judgment");
    settle(&mut foreign);
    assert_eq!(foreign.object_view(small).zone, Zone::Graveyard);
    play(&mut g, p, "Day of Judgment");
    assert_eq!(g.object_view(evangel).zone, Zone::Graveyard);
    for id in [victim, evangel, one] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(small));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Hand);
}

#[test]
fn flicker_restores_ownership_rechooses_a_bearer_and_leaves_tokens_gone() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let stolen = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let first = g.object_ref(stolen);
    g.change_controller(first, p);
    g.add_counter(stolen, CounterKind::PlusOne, 1);
    let aura = attach(&mut g, p, "Indomitable Will", own);
    play(&mut g, p, "Omen of the Sun");
    settle(&mut g);
    let token = tokens(&g, p, 5241)[0].id;
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let spell = put(&mut g, p, "Flicker of Fate", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(land));
    for id in [stolen, aura, token] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        pay(&mut child);
        passes(&mut child);
        if id == aura {
            branch(&mut child, Action::ChooseAuraAttachment { object: first });
            settle(&mut child);
            assert_eq!(child.object_view(aura).attached_to, Some(first));
            assert_eq!(stats(&child, own), (3, 3));
        } else if id == stolen {
            let new = child.object_view(stolen);
            assert_ne!(new.reference, first);
            assert_eq!(
                (new.zone, new.controller, new.tapped),
                (Zone::Battlefield, p.other(), false)
            );
            assert_eq!(stats(&child, stolen), (2, 2));
        } else {
            soldiers(&child, p, 1);
            assert!(!child.on_battlefield(token));
        }
    }
}

pub(super) fn search_to_hand(g: &mut Game, p: Player, card: CardId, wrong: &[CardId]) {
    assert!(g.observe(p).search_choice.is_some());
    assert!(g.observe(p.other()).search_choice.is_none());
    let rng = g.state.rng;
    for &card in wrong {
        reject(g, Action::ChooseSearch { card });
    }
    let mut miss = g.clone();
    branch(&mut miss, Action::FinishSearch);
    settle(&mut miss);
    assert_ne!(miss.state.rng, rng);
    assert_eq!(miss.object_view(card).zone, Zone::Library);
    assert!(miss.observe(p.other()).zone_reveals.is_empty());
    branch(g, Action::ChooseSearch { card });
    if g.legal_actions().contains(&Action::FinishSearch) {
        branch(g, Action::FinishSearch);
    }
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    let other = g.observe(p.other());
    assert_eq!(
        other.zone_reveals,
        [ZoneRevealView {
            card: g.object_view(card).card,
            owner: p,
            from: Zone::Library
        }]
    );
    assert!(other.known_hand.contains(&g.object_ref(card)));
}

#[test]
fn pilgrim_may_skip_the_search_but_tutor_searches_for_any_enchantment() {
    let p = Player::P0;
    for (name, optional) in [("Heliod's Pilgrim", true), ("Idyllic Tutor", false)] {
        let mut g = scenario(p);
        let wrong = put(&mut g, p, "Bear Cub", Zone::Library);
        let aura = put(&mut g, p, "Indomitable Will", Zone::Library);
        let body = put(&mut g, p, "Nyxborn Courser", Zone::Library);
        let foreign = put(&mut g, p.other(), "Indomitable Will", Zone::Library);
        let rng = g.state.rng;
        play(&mut g, p, name);
        if optional {
            passes(&mut g);
            let mut skip = g.clone();
            branch(&mut skip, Action::ChooseOptional { accept: false });
            settle(&mut skip);
            assert_eq!(skip.state.rng, rng);
            assert_eq!(skip.hand_count(p), 0);
            branch(&mut g, Action::ChooseOptional { accept: true });
            reject(&mut g, Action::ChooseSearch { card: body });
        } else {
            search_to_hand(&mut g.clone(), p, body, &[wrong, foreign]);
        }
        search_to_hand(&mut g, p, aura, &[wrong, foreign]);
        settle(&mut g);
        assert_eq!(g.hand_count(p), 1);
    }
}

#[test]
fn storyteller_uses_the_mana_value_of_the_enchantment_only_when_moved() {
    let p = Player::P1;
    let mut g = scenario(p);
    let other = put(&mut g, p.other(), "Indomitable Will", Zone::Graveyard);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let card = put(&mut g, p, "Nyxborn Seaguard", Zone::Graveyard);
    play(&mut g, p, "Lagonna-Band Storyteller");
    reject(&mut g, target(other));
    reject(&mut g, target(wrong));
    aim(&mut g, Target::Card(card));
    let mut stale = g.clone();
    stale.move_object(card, Zone::Hand);
    stale.move_object(card, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, STARTING_LIFE);
    passes(&mut g);
    for accept in [false, true] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseOptional { accept });
        settle(&mut child);
        let state = &child.state.players[p.index()];
        assert_eq!(state.life, STARTING_LIFE + if accept { 4 } else { 0 });
        assert_eq!(state.library.last() == Some(&card), accept);
        assert_eq!(
            child.object_view(card).zone,
            if accept {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn leonin_must_exile_one_opposing_grave_card_on_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let victim = put(&mut g, p.other(), "Island", Zone::Graveyard);
    let keep = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let cat = play(&mut g, p, "Leonin of the Lost Pride");
    murder(&mut g, p, cat);
    reject(&mut g, target(cat));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.object_view(keep).zone, Zone::Graveyard);
}

#[test]
fn shimmerwing_can_bounce_one_other_controlled_enchantment_to_its_owner() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = play(&mut g, p, "Shimmerwing Chimera");
    assert!(g.keywords(source).contains(Keywords::FLYING));
    let stolen = put(&mut g, p.other(), "Nyxborn Courser", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Glorious Anthem", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), p);
    let mut other = g.clone();
    other.state.active = p.other();
    other.begin_step(Step::Upkeep);
    other.prepare_triggers();
    assert!(other.state.stack.is_empty());
    assert_eq!(other.state.pending, Pending::Priority);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    for id in [foreign, bear, source] {
        reject(&mut g, target(id));
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert!(decline.on_battlefield(stolen));
    aim(&mut g, Target::Card(stolen));
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert_eq!(g.hand_count(p.other()), 1);
    assert_eq!(g.hand_count(p), 0);
}
