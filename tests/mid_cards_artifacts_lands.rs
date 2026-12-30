//! Actual spell, activated ability, and back-face scenarios for Midnight Hunt.
use crate::support::*;
use rustmage::CardName;
use rustmage_core::{cards::*, engine::*};

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(g: &mut Game, id: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn mana(card: CardId, ability: u16, generic: u32, color: usize) -> Action {
    let mut production = [0; 6];
    production[color] = 1;
    Action::ActivateMana {
        card,
        ability,
        counter_payment: Counters::default(),
        payment: [0, 0, 0, 0, 0, generic],
        production,
    }
}

fn activate(g: &mut Game, card: CardId, ability: u16, aimed: Option<CardId>, generic: u32) {
    act(g, announce_ability(card, ability));
    if let Some(id) = aimed {
        target(g, id);
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if g.state.announcing.is_some() {
        act(
            g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, generic],
            },
        );
    }
}

#[test]
fn wake_to_slaughter_returns_the_opponents_pick_and_exiles_only_the_other_incarnation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Wake to Slaughter", Zone::Hand);
    let a = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let b = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    let base = g.snapshot();
    for n in 0..=2 {
        g.restore(&base).unwrap();
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        for &id in &[a, b][..n] {
            target(&mut g, id);
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        pair(&mut g);
        if n > 0 {
            assert_eq!(g.actor(), Some(p.other()));
            let picked = if n == 2 { b } else { a };
            let object = g.object_ref(picked);
            act(&mut g, Action::SelectGraveyardReturn { object });
            assert_eq!(g.object_view(picked).zone, Zone::Hand);
        }
        settle(&mut g);
        if n == 2 {
            assert!(g.on_battlefield(a) && g.keywords(a).contains(Keywords::HASTE));
            let mut blink = g.clone();
            blink.move_object(a, Zone::Exile);
            blink.move_object(a, Zone::Battlefield);
            for child in [&mut g, &mut blink] {
                child.begin_step(Step::End);
                child.prepare_triggers();
                settle(child);
            }
            assert_eq!(g.object_view(a).zone, Zone::Exile);
            assert!(blink.on_battlefield(a));
        } else {
            assert_eq!(g.object_view(b).zone, Zone::Graveyard);
        }
    }
    g.restore(&base).unwrap();
    g.move_object(spell, Zone::Graveyard);
    act(&mut g, Action::AnnounceFlashback { card: spell });
    target(&mut g, a);
    act(&mut g, Action::FinishTargets);
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 5],
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 1, 0, 4],
        },
    );
    g.move_object(a, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
}

#[test]
fn winterthorn_allows_each_target_independently_and_skips_only_the_next_untap() {
    let p = Player::P1;
    for own in [false, true] {
        for foe in [false, true] {
            let mut g = scenario(p);
            let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            let spell = put(
                &mut g,
                p,
                "Winterthorn Blessing",
                if foe { Zone::Graveyard } else { Zone::Hand },
            );
            act(
                &mut g,
                if foe {
                    Action::AnnounceFlashback { card: spell }
                } else {
                    Action::AnnounceCast { card: spell }
                },
            );
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(b),
                },
            );
            if own {
                target(&mut g, a);
            } else {
                act(&mut g, Action::FinishTargets);
            }
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(a),
                },
            );
            if foe {
                target(&mut g, b);
            } else {
                act(&mut g, Action::FinishTargets);
            }
            act(
                &mut g,
                Action::PayCosts {
                    payment: [0, 1, 0, 0, 1, u32::from(foe)],
                },
            );
            settle(&mut g);
            assert_eq!(g.counter_count(a, CounterKind::PlusOne), u64::from(own));
            assert_eq!(g.counter_count(b, CounterKind::PlusOne), 0);
            assert!(!g.object_view(a).tapped);
            assert_eq!(g.object_view(b).tapped, foe);
            assert_eq!(
                g.object_view(spell).zone,
                if foe { Zone::Exile } else { Zone::Graveyard }
            );
            g.state.objects[a as usize].tapped = true;
            g.finish_cleanup();
            assert_eq!(g.state.active, p.other());
            assert_eq!(g.object_view(b).tapped, foe);
            g.finish_cleanup();
            assert!(!g.object_view(a).tapped);
            g.finish_cleanup();
            assert!(!g.object_view(b).tapped);
        }
    }
}

#[test]
fn the_celestus_establishes_day_and_loots_only_on_a_transition() {
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "The Celestus", Zone::Hand);
    let discard = put(&mut g, p, "Mountain", Zone::Hand);
    cast(&mut g, id, None);
    settle(&mut g);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    assert_eq!(g.state.players[p.index()].life, 20);
    for c in 0..5 {
        let mut child = g.clone();
        act(&mut child, mana(id, 0, 0, c));
        assert!(child.object_view(id).tapped);
        assert_eq!(
            child.state.players[p.index()].mana[c],
            g.state.players[p.index()].mana[c] + 1
        );
    }
    reject(&mut g, mana(id, 0, 0, 5));
    let mut late = g.clone();
    late.state.step = Step::End;
    reject(&mut late, announce_ability(id, 1));
    activate(&mut g, id, 1, None, 3);
    pair(&mut g);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    pair(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    let snap = g.snapshot();
    act(&mut g, Action::ChooseOptional { accept: false });
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    g.restore(&snap).unwrap();
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::Discard { card: discard });
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    g.become_day_night(DayNight::Day);
    g.prepare_triggers();
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: false });
    assert_eq!(g.state.players[p.index()].life, 22);
}

#[test]
fn candleguide_exiles_from_either_grave_and_filters_without_tapping() {
    let p = Player::P0;
    for owner in [None, Some(p), Some(p.other())] {
        let mut g = scenario(p);
        let card = put(&mut g, owner.unwrap_or(p), "Island", Zone::Graveyard);
        let guide = put(&mut g, p, "Crossroads Candleguide", Zone::Hand);
        cast(&mut g, guide, None);
        pair(&mut g);
        if owner.is_some() {
            target(&mut g, card);
        } else {
            act(&mut g, Action::FinishTargets);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if owner.is_some() {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(stats(&g, guide), (3, 4));
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
        act(&mut g, mana(guide, 0, 2, 4));
        act(&mut g, mana(guide, 0, 2, 1));
        assert_eq!(g.state.players[p.index()].mana, [0, 1, 0, 0, 1, 0]);
        assert!(!g.object_view(guide).tapped);
    }
}

#[test]
fn jack_o_lantern_draws_after_its_optional_target_and_can_filter_from_the_grave() {
    let p = Player::P1;
    for (choose_target, stale) in [(false, false), (true, false), (true, true)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Jack-o'-Lantern", Zone::Battlefield);
        let buried = put(&mut g, p.other(), "Short Bow", Zone::Graveyard);
        activate(&mut g, source, 0, choose_target.then_some(buried), 1);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        if stale {
            g.move_object(buried, Zone::Hand);
            g.move_object(buried, Zone::Graveyard);
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(!stale)
        );
        assert_eq!(
            g.object_view(buried).zone,
            if choose_target && !stale {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, Action::AnnounceCast { card: shock });
        act(&mut g, mana(source, 1, 1, 3));
        assert_eq!(g.object_view(source).zone, Zone::Exile);
        act(&mut g, Action::AnnounceCast { card: shock });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 18);
    }
}

#[test]
fn moonsilver_key_privately_finds_a_mana_artifact_or_basic_land_and_shuffles() {
    let p = Player::P0;
    let mut g = scenario(p);
    let key = put(&mut g, p, "Moonsilver Key", Zone::Battlefield);
    let basic = put(&mut g, p, "Island", Zone::Library);
    let rock = put(&mut g, p, "The Celestus", Zone::Library);
    let bow = put(&mut g, p, "Short Bow", Zone::Library);
    let creature = put(&mut g, p, "Llanowar Elves", Zone::Library);
    let land = put(&mut g, p, "Deserted Beach", Zone::Library);
    activate(&mut g, key, 0, None, 1);
    assert_eq!(g.object_view(key).zone, Zone::Graveyard);
    pair(&mut g);
    assert!(g.observe(p.other()).search_choice.is_none());
    for id in [bow, creature, land] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    let saved = g.snapshot();
    for selection in [None, Some(basic), Some(rock)] {
        g.restore(&saved).unwrap();
        let rng = g.state.rng;
        if let Some(card) = selection {
            act(&mut g, Action::ChooseSearch { card });
        }
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_ne!(g.state.rng, rng);
        for card in [basic, rock] {
            assert_eq!(
                g.object_view(card).zone,
                if Some(card) == selection {
                    Zone::Hand
                } else {
                    Zone::Library
                }
            );
        }
    }
}

#[test]
fn mystic_skull_transforms_tapped_and_only_its_controllers_lands_gain_colored_mana() {
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Mystic Skull", Zone::Battlefield);
    let own = put(&mut g, p, "Plains", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Plains", Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let exact = g.object_ref(id);
    let granted = |card, color| {
        let mut production = [0; 6];
        production[color] = 1;
        Action::TapGrantedMana {
            card,
            grantor: exact,
            production,
        }
    };
    for color in 0..5 {
        let mut front = g.clone();
        act(&mut front, mana(id, 0, 1, color));
        assert!(front.object_view(id).tapped);
        assert_eq!(front.object_view(id).name, "Mystic Skull");
    }
    reject(&mut g, granted(own, 1));
    activate(&mut g, id, 1, None, 5);
    settle(&mut g);
    assert_eq!(g.object_ref(id), exact);
    assert_eq!(g.object_view(id).name, "Mystic Monstrosity");
    assert_eq!(stats(&g, id), (5, 6));
    assert!(g.object_view(id).is_creature() && g.object_view(id).tapped);
    for color in 0..5 {
        let mut child = g.clone();
        act(&mut child, granted(own, color));
        assert!(child.object_view(own).tapped);
    }
    reject(&mut g, granted(own, 5));
    reject(&mut g, granted(creature, 1));
    let mut foe = g.clone();
    act(&mut foe, Action::Pass);
    reject(&mut foe, granted(enemy, 2));
    g.move_object(id, Zone::Graveyard);
    reject(&mut g, granted(own, 1));
    assert_eq!(g.object_view(id).name, "Mystic Skull");
}

#[test]
fn pithing_needle_names_a_land_without_a_hand_reveal_and_preserves_mana_abilities() {
    let p = Player::P0;
    let mut g = scenario(p);
    let needle = put(&mut g, p, "Pithing Needle", Zone::Hand);
    let name = "Boseiju, Who Endures";
    let land = put(&mut g, p, name, Zone::Battlefield);
    let hidden = put(&mut g, p, name, Zone::Hand);
    put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    put(&mut g, p.other(), "Shock", Zone::Hand);
    let channel = announce_ability(hidden, 1);
    assert!(g.legal_actions().contains(&channel));
    cast(&mut g, needle, None);
    pair(&mut g);
    for viewer in [p, p.other()] {
        assert!(
            g.observe(viewer)
                .entry_value
                .unwrap()
                .opponent_hand
                .is_none()
        );
    }
    let before = g.snapshot();
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
        },
    );
    reject(&mut g, channel.clone());
    act(&mut g, mana(land, 0, 0, 4));
    g.move_object(needle, Zone::Graveyard);
    assert!(g.legal_actions().contains(&channel));
    g.restore(&before).unwrap();
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Forest").unwrap()),
        },
    );
    act(&mut g, channel);
}

#[test]
fn silver_bolt_destroys_only_a_werewolf_actually_dealt_its_damage() {
    let p = Player::P0;
    for (name, indestructible, dies) in [
        ("Tavern Ruffian", false, true),
        ("Tavern Ruffian", true, false),
        ("Gigantosaurus", false, false),
    ] {
        let mut g = scenario(p);
        let id = put(&mut g, p, "Silver Bolt", Zone::Battlefield);
        let victim = put(&mut g, p.other(), name, Zone::Battlefield);
        if indestructible {
            g.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        activate(&mut g, id, 0, Some(victim), 3);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        let mut protected = g.clone();
        protected.add_counter(victim, CounterKind::Shield, 1);
        settle(&mut protected);
        assert!(protected.on_battlefield(victim));
        assert_eq!(protected.object_view(victim).damage, 0);
        assert_eq!(protected.counter_count(victim, CounterKind::Shield), 0);
        settle(&mut g);
        assert_eq!(g.on_battlefield(victim), !dies);
        if !dies {
            assert_eq!(g.object_view(victim).damage, 3);
        }
    }
}

#[test]
fn stuffed_bear_animation_retains_artifact_status_counters_and_summoning_sickness() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Stuffed Bear", Zone::Hand);
    cast(&mut g, id, None);
    settle(&mut g);
    assert!(!g.object_view(id).is_creature());
    g.add_counter(id, CounterKind::PlusOne, 1);
    activate(&mut g, id, 0, None, 2);
    settle(&mut g);
    let bear = g.object_view(id);
    assert!(bear.is_creature() && bear.has_subtype("Bear") && bear.kinds & 16 != 0);
    assert_eq!(bear.colors, 16);
    assert_eq!(stats(&g, id), (5, 5));
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    reject(&mut combat, Action::Attack { card: id });
    g.finish_cleanup();
    let artifact = g.object_view(id);
    assert!(!artifact.is_creature() && !artifact.has_subtype("Bear"));
    assert_eq!(artifact.colors, 0);
    assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
}

#[test]
fn field_of_ruin_requires_an_opposing_nonbasic_and_both_players_search_for_basics() {
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Field of Ruin", Zone::Battlefield);
    let mine = put(&mut g, p, "Hostile Hostel", Zone::Battlefield);
    let basic = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Deserted Beach", Zone::Battlefield);
    let a = put(&mut g, p, "Island", Zone::Library);
    let b = put(&mut g, p.other(), "Swamp", Zone::Library);
    let mut manual = g.clone();
    act(&mut manual, mana(id, 0, 0, 5));
    assert!(manual.object_view(id).tapped);
    act(&mut g, announce_ability(id, 1));
    for illegal in [id, mine, basic] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(illegal),
            },
        );
    }
    target(&mut g, victim);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let saved = g.snapshot();
    g.move_object(victim, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Library);
    for indestructible in [false, true] {
        g.restore(&saved).unwrap();
        if indestructible {
            g.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        pair(&mut g);
        assert_eq!(g.on_battlefield(victim), indestructible);
        act(&mut g, Action::ChooseSearch { card: a });
        act(&mut g, Action::FinishSearch);
        assert_eq!(g.object_view(a).zone, Zone::Library);
        assert_eq!(g.actor(), Some(p.other()));
        assert_eq!(
            g.observe(p.other())
                .optional_search_sequence
                .unwrap()
                .simultaneous
                .unwrap(),
            [None; 2]
        );
        act(&mut g, Action::ChooseSearch { card: b });
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        for land in [a, b] {
            assert!(g.on_battlefield(land) && !g.object_view(land).tapped);
        }
    }
}

fn feed_hostel(g: &mut Game, hostel: CardId, creature: CardId) {
    act(g, announce_ability(hostel, 1));
    let object = g.object_ref(creature);
    let sacrifice = Action::ChooseAdditionalCost { object };
    for _ in 0..8 {
        if g.state.announcing.is_none() {
            break;
        }
        let actions = g.legal_actions();
        if actions.contains(&sacrifice) {
            act(g, sacrifice.clone());
        } else if actions.contains(&Action::BeginOrderedCosts) {
            act(g, Action::BeginOrderedCosts);
        } else if let Some(clause) = actions
            .iter()
            .find(|a| matches!(a, Action::ChooseCastCost { .. }))
        {
            act(g, clause.clone());
        } else {
            act(
                g,
                Action::PayCosts {
                    payment: [0, 0, 0, 0, 0, 1],
                },
            );
        }
    }
    assert!(g.state.announcing.is_none());
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    settle(g);
}
fn attack_with_inn(g: &mut Game, inn: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: inn });
    act(g, Action::FinishAttackers);
    pair(g);
}
fn exile_for_inn(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    act(g, Action::SelectResolutionExile { object });
    settle(g);
}

#[test]
fn hostile_hostel_transforms_untapped_and_the_inn_counts_its_linked_creatures_across_phasing() {
    let p = Player::P0;
    let mut g = scenario(p);
    let inn = put(&mut g, p, "Hostile Hostel", Zone::Battlefield);
    let exact = g.object_ref(inn);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let c = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    let artifact = put(&mut g, p, "Short Bow", Zone::Graveyard);
    let mut colorless = g.clone();
    act(&mut colorless, mana(inn, 0, 0, 5));
    assert!(colorless.object_view(inn).tapped);
    let mut instant = g.clone();
    instant.state.step = Step::End;
    reject(&mut instant, announce_ability(inn, 1));
    g.add_counter(inn, CounterKind::Charge, 1);
    for (ix, creature) in [a, b, c].into_iter().enumerate() {
        if ix != 0 {
            g.finish_cleanup();
            g.finish_cleanup();
            g.state.step = Step::Main1;
            g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        }
        feed_hostel(&mut g, inn, creature);
        assert_eq!(g.object_ref(inn), exact);
        assert_eq!(g.counter_count(inn, CounterKind::Charge), 1);
        if ix < 2 {
            assert_eq!(g.counter_count(inn, CounterKind::Soul), ix as u64 + 1);
            assert_eq!(g.object_view(inn).name, "Hostile Hostel");
            assert!(g.object_view(inn).tapped);
        }
    }
    assert_eq!(g.object_view(inn).name, "Creeping Inn");
    assert_eq!(g.counter_count(inn, CounterKind::Soul), 0);
    assert!(!g.object_view(inn).tapped);
    assert_eq!(stats(&g, inn), (3, 7));
    let mut doubled = g.clone();
    put(
        &mut doubled,
        p,
        "Bloodletter of Aclazotz",
        Zone::Battlefield,
    );
    attack_with_inn(&mut doubled, inn);
    exile_for_inn(&mut doubled, a);
    assert_eq!(doubled.state.players[p.other().index()].life, 18);
    assert_eq!(doubled.state.players[p.index()].life, 21);

    attack_with_inn(&mut g, inn);
    let selection = g.snapshot();
    choose_reject_exile(&mut g, other);
    choose_reject_exile(&mut g, artifact);
    choose(&mut g, |a| {
        matches!(
            a,
            Action::DeclineEffectPayment | Action::ChooseOptional { accept: false }
        )
    });
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    g.restore(&selection).unwrap();
    exile_for_inn(&mut g, a);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.state.players[p.other().index()].life, 19);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    activate(&mut g, inn, 0, None, 4);
    settle(&mut g);
    assert!(g.object_view(inn).phased_out);
    g.finish_cleanup();
    assert!(g.object_view(inn).phased_out);
    g.finish_cleanup();
    assert!(!g.object_view(inn).phased_out);
    assert_eq!(g.object_ref(inn), exact);
    attack_with_inn(&mut g, inn);
    let mut smaller = g.clone();
    smaller.move_object(a, Zone::Hand);
    exile_for_inn(&mut smaller, b);
    assert_eq!(smaller.state.players[p.index()].life, 22);
    exile_for_inn(&mut g, b);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}
fn choose_reject_exile(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    reject(g, Action::SelectResolutionExile { object });
}
#[test]
fn silver_bolt_and_the_black_arrow_follow_redirected_damage_and_respect_prevention() {
    let defender = Player::P0;
    for (arrow, subtype, amount) in [(false, "Werewolf", 3), (true, "Dragon", 1)] {
        let mut g = scenario(defender);
        let leyline = put(&mut g, defender, "Leyline of Transformation", Zone::Hand);
        cast(&mut g, leyline, None);
        pair(&mut g);
        act(
            &mut g,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::CreatureType(CreatureType::from_name(subtype).unwrap()),
            },
        );
        settle(&mut g);
        let turtle = put(&mut g, defender, "Ancient Adamantoise", Zone::Battlefield);
        let original = put(&mut g, defender, "Bear Cub", Zone::Battlefield);
        let source = put(
            &mut g,
            defender.other(),
            if arrow {
                "The Black Arrow"
            } else {
                "Silver Bolt"
            },
            if arrow { Zone::Hand } else { Zone::Battlefield },
        );
        act(&mut g, Action::Pass);
        if arrow {
            cast(&mut g, source, None);
            pair(&mut g);
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(defender),
                },
            );
        } else {
            activate(&mut g, source, 0, Some(original), 3);
        }
        let pending = g.snapshot();
        for (keep_subtype, shield) in [(true, false), (false, false), (true, true)] {
            g.restore(&pending).unwrap();
            if !keep_subtype {
                g.move_object(leyline, Zone::Hand);
            }
            if shield {
                g.add_counter(turtle, CounterKind::Shield, 1);
            }
            settle(&mut g);
            assert_eq!(g.state.players[defender.index()].life, 20);
            assert!(g.on_battlefield(original));
            assert_eq!(g.object_view(original).damage, 0);
            if keep_subtype && !shield {
                // Adamantoise's own death ability exiles it after destruction.
                assert_eq!(g.object_view(turtle).zone, Zone::Exile);
            } else {
                assert!(g.on_battlefield(turtle));
                assert_eq!(
                    g.object_view(turtle).damage,
                    if shield { 0 } else { amount }
                );
                assert_eq!(g.counter_count(turtle, CounterKind::Shield), 0);
            }
        }
    }
}
