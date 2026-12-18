//! The order of returns, controller of granted abilities and live attachments matter.
use super::d_casts::walker;
use super::d_library::{P, Q, passes, play, target, use_ability};
use crate::flows::{self, start_step};
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const SIONA: &str = "Siona, Captain of the Pyleas";
const CALIX: &str = "Calix, Destiny's Hand";
const INSIGHT: &str = "Staggering Insight";

fn attach(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    branch(g, Action::ChooseAuraAttachment { object });
}

#[test]
fn lion_protects_itself_then_returns_as_an_aura_with_only_the_bearer_ability() {
    let mut g = scenario(P);
    let id = play(&mut g, "Bronzehide Lion", None);
    settle(&mut g);
    assert_eq!(stats(&g, id), (3, 3));
    let mut protect = g.clone();
    protect.state.players[P.index()].mana = [1, 0, 0, 0, 1, 0];
    use_ability(&mut protect, id, 0, &[]);
    settle(&mut protect);
    assert_eq!(protect.state.players[P.index()].mana, [0; 6]);
    assert!(protect.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    protect.finish_cleanup();
    assert!(!protect.keywords(id).contains(Keywords::INDESTRUCTIBLE));

    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mut alone = g.clone();
    play(&mut alone, "Murder", Some(Target::Card(id)));
    settle(&mut alone);
    assert_eq!(alone.object_view(id).zone, Zone::Graveyard);

    let host = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Murder", Some(Target::Card(id)));
    passes(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(id, Zone::Hand);
    stale.move_object(id, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
    passes(&mut g);
    let object = g.object_ref(enemy);
    reject(&mut g, Action::ChooseAuraAttachment { object });
    let view = g.observe(P);
    let selected = rustmage::policy::smoke_index_from_observation(&view, &view.actions);
    assert_eq!(
        view.actions[selected],
        Action::ChooseAuraAttachment {
            object: g.object_ref(host)
        }
    );
    attach(&mut g, host);
    settle(&mut g);
    let aura = g.object_view(id);
    assert_eq!(
        (aura.kinds, aura.attached_to),
        (32, Some(g.object_ref(host)))
    );
    assert!(aura.has_subtype("Aura") && !aura.has_subtype("Cat"));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let granted=g.legal_actions().into_iter().find(|a|matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if *source==aura.reference)).unwrap();
    let mut blink = g.clone();
    blink.move_object(id, Zone::Exile);
    blink.move_object(id, Zone::Battlefield);
    reject(&mut blink, granted.clone());
    assert!(blink.object_view(id).has_subtype("Cat"));
    g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, granted.clone());
    g.state.players[P.index()].mana[4] = 1;
    branch(&mut g, granted);
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(host).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    g.finish_cleanup();
    assert!(!g.keywords(host).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn lion_keeps_its_death_trigger_when_the_stars_remove_its_creature_type() {
    let mut g = scenario(P);
    let host = put(&mut g, P, "Nyxborn Brute", Zone::Battlefield);
    let lion = play(&mut g, "Bronzehide Lion", None);
    settle(&mut g);
    let stars = play(&mut g, "One with the Stars", Some(Target::Card(lion)));
    settle(&mut g);
    assert_eq!(g.object_view(stars).attached_to, Some(g.object_ref(lion)));
    assert_eq!(g.object_view(lion).kinds, 32);

    let destroy = |g: &mut Game| {
        let spell = put(g, P, "Return to Nature", Zone::Hand);
        act(g, Action::AnnounceCast { card: spell });
        act(g, Action::ChooseMode { mode: 1 });
        crate::thb::aim(g, Target::Card(lion));
        pay(g);
        passes(g);
        assert_eq!(g.object_view(lion).zone, Zone::Graveyard);
    };
    destroy(&mut g);
    assert_eq!(g.object_view(stars).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1, "the Lion died as an enchantment");
    passes(&mut g);
    attach(&mut g, host);
    settle(&mut g);
    let aura = g.object_view(lion);
    assert!(aura.has_subtype("Aura") && !aura.is_creature());
    assert_eq!(aura.attached_to, Some(g.object_ref(host)));

    // The new Aura has lost the original death ability.
    destroy(&mut g);
    assert!(g.state.stack.is_empty());
}

#[test]
fn calix_and_siona_privately_look_then_reveal_only_a_chosen_enchantment_or_aura() {
    for (is_calix, n) in [(true, 4usize), (false, 7)] {
        let (mut g, walker) = walker(CALIX, 4);
        let outside = put(&mut g, P, "Pacifism", Zone::Library);
        let mut group = Vec::new();
        for _ in 0..n - 3 {
            group.push(put(&mut g, P, "Forest", Zone::Library));
        }
        let plain = put(&mut g, P, "Bear Cub", Zone::Library);
        let enchantment = put(&mut g, P, "Glorious Anthem", Zone::Library);
        let aura = put(&mut g, P, INSIGHT, Zone::Library);
        group.extend([plain, enchantment, aura]);
        if is_calix {
            use_ability(&mut g, walker, 0, &[]);
            assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
        } else {
            play(&mut g, SIONA, None);
            passes(&mut g);
        }
        passes(&mut g);
        assert!(g.observe(Q).library_selection.is_none());
        let look = g.observe(P).library_selection.unwrap();
        assert_eq!(
            (look.remaining.len(), look.minimum, look.maximum),
            (n, 0, 1)
        );
        for card in [outside, plain] {
            reject(&mut g, Action::SelectLibrary { card });
        }
        let mut decline = g.clone();
        branch(&mut decline, Action::FinishLibrarySelection);
        settle(&mut decline);
        assert_eq!(decline.hand_count(P), 0);
        assert!(
            group
                .iter()
                .all(|id| decline.state.players[P.index()].library[..n].contains(id))
        );
        if !is_calix {
            reject(&mut g, Action::SelectLibrary { card: enchantment });
        }
        let pick = if is_calix { enchantment } else { aura };
        assert!(
            g.legal_actions()
                .contains(&Action::SelectLibrary { card: aura })
        );
        branch(&mut g, Action::SelectLibrary { card: pick });
        branch(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        assert_eq!(g.object_view(pick).zone, Zone::Hand);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(pick)));
        assert_eq!(g.top_library_card(P), Some(outside));
        for id in group {
            if id != pick {
                assert!(g.state.players[P.index()].library[..n - 1].contains(&id));
            }
        }
    }
}

#[test]
fn siona_counts_both_aura_entry_and_movement_between_friendly_creatures() {
    let mut g = scenario(P);
    let siona = put(&mut g, P, SIONA, Zone::Battlefield);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Pacifism", Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 0);
    let aura = play(&mut g, INSIGHT, Some(Target::Card(siona)));
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    put(
        &mut g,
        P,
        "Halvar, God of Battle // Sword of the Realms",
        Zone::Battlefield,
    );
    start_step(&mut g, Step::BeginCombat);
    flows::choose_targets(&mut g, &[Target::Card(aura), Target::Card(friend)]);
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(friend)));
    let soldiers: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(soldiers.len(), 2);
    for id in soldiers {
        assert_eq!(g.object_view(id).card, Card::from_catalogue_id(5241));
    }
}

#[test]
fn two_insights_grant_the_bearer_two_draws_and_one_lifelink_event() {
    let mut g = scenario(P);
    let bearer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for _ in 0..2 {
        play(&mut g, INSIGHT, Some(Target::Card(bearer)));
        settle(&mut g);
    }
    assert_eq!(stats(&g, bearer), (4, 4));
    assert!(g.keywords(bearer).contains(Keywords::LIFELINK));
    g.finish_cleanup();
    flows::attack(&mut g, bearer);
    let hands = [g.hand_count(P), g.hand_count(Q)];
    flows::advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!([g.hand_count(P), g.hand_count(Q)], [hands[0], hands[1] + 2]);
    assert_eq!(g.state.players[Q.index()].life, 24);
    assert_eq!(g.state.players[P.index()].life, 16);
}

#[test]
fn rise_to_glory_chooses_either_group_or_both_and_rechecks_each_incarnation() {
    for mode in 0..=2 {
        let mut g = scenario(P);
        let aura = put(&mut g, P, INSIGHT, Zone::Graveyard);
        let creature = put(&mut g, P, "Bear Cub", Zone::Graveyard);
        let foreign = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
        let non_aura = put(&mut g, P, "Glorious Anthem", Zone::Graveyard);
        let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, P, "Rise to Glory", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        branch(&mut g, Action::ChooseMode { mode });
        if mode != 1 {
            reject(&mut g, target(foreign));
            branch(&mut g, target(creature));
        }
        if mode != 0 {
            reject(&mut g, target(non_aura));
            branch(&mut g, target(aura));
        }
        pay(&mut g);
        for gone in [None, Some(creature), Some(aura)] {
            if mode != 2 && gone.is_some() {
                continue;
            }
            let mut child = g.clone();
            if let Some(id) = gone {
                child.move_object(id, Zone::Hand);
                child.move_object(id, Zone::Graveyard);
            }
            passes(&mut child);
            let returned = mode != 1 && gone != Some(creature);
            assert_eq!(child.on_battlefield(creature), returned);
            if mode != 0 && gone != Some(aura) {
                let host = if returned { creature } else { other };
                attach(&mut child, host);
                assert_eq!(
                    child.object_view(aura).attached_to,
                    Some(child.object_ref(host))
                );
                assert_eq!(stats(&child, host), (3, 3));
            } else {
                assert_eq!(child.object_view(aura).zone, Zone::Graveyard);
            }
            settle(&mut child);
        }
    }
}

#[test]
fn calix_exile_ends_with_the_enchantment_independently_of_the_planeswalker() {
    let (mut g, calix) = walker(CALIX, 4);
    let anchor = put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let tool = put(&mut g, Q, "Goldvein Pick", Zone::Battlefield);
    flows::announce_activation(&mut g, calix, 1);
    for id in [anchor, ally, tool] {
        reject(&mut g, target(id));
    }
    assert!(g.legal_actions().contains(&target(foreign)));
    act(&mut g, target(victim));
    for id in [ally, foreign] {
        reject(&mut g, target(id));
    }
    act(&mut g, target(anchor));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.counter_count(calix, CounterKind::Loyalty), 1);
    for id in [anchor, victim] {
        let mut stale = g.clone();
        stale.move_object(id, Zone::Exile);
        stale.move_object(id, Zone::Battlefield);
        settle(&mut stale);
        assert!(stale.on_battlefield(victim));
    }
    g.move_object(calix, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    play(&mut g, "Disenchant", Some(Target::Card(anchor)));
    settle(&mut g);
    assert!(g.on_battlefield(victim));
    assert_eq!(g.object_view(victim).controller, Q);
}

fn timestamps(g: &mut Game) {
    while matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
        choose(g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
}

#[test]
fn calix_returns_enchantments_simultaneously_so_auras_need_a_preexisting_bearer() {
    for with_host in [false, true] {
        let (mut g, calix) = walker(CALIX, 4);
        g.add_counter(calix, CounterKind::Loyalty, 3);
        let host = with_host.then(|| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
        let aura = put(&mut g, P, INSIGHT, Zone::Graveyard);
        let creature = put(&mut g, P, "Eidolon of Inspiration", Zone::Graveyard);
        let other = put(&mut g, Q, "Glorious Anthem", Zone::Graveyard);
        let non = put(&mut g, P, "Hill Giant", Zone::Graveyard);
        use_ability(&mut g, calix, 2, &[]);
        assert_eq!(g.object_view(calix).zone, Zone::Graveyard);
        passes(&mut g);
        timestamps(&mut g);
        if let Some(id) = host {
            let object = g.object_ref(creature);
            reject(&mut g, Action::ChooseAuraAttachment { object });
            attach(&mut g, id);
        }
        timestamps(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(creature));
        assert_eq!(g.on_battlefield(aura), with_host);
        assert_eq!(
            g.object_view(aura).attached_to,
            host.map(|id| g.object_ref(id))
        );
        for id in [other, non] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}
