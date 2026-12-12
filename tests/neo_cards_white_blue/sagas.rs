use super::*;

fn chapter(g: &mut Game, source: CardId, n: u16) {
    let before = u64::from(n - 1);
    g.set_counters(source, Counters::of(CounterKind::Lore, u64::from(n)));
    g.lore_counters_added(g.object_ref(source), before);
    g.prepare_triggers();
}
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn saga(g: &mut Game, p: Player, name: &str) -> CardId {
    put(g, p, name, Zone::Battlefield)
}

#[test]
fn all_eight_third_chapters_exile_and_return_the_back_face_under_the_ability_controllers_control() {
    let p = Player::P0;
    for (front, back, printed, keyword) in [
        (
            "Befriending the Moths // Imperial Moth",
            "Imperial Moth",
            (2, 4),
            Keywords::FLYING,
        ),
        (
            "Era of Enlightenment // Hand of Enlightenment",
            "Hand of Enlightenment",
            (2, 2),
            Keywords::FIRST_STRIKE,
        ),
        (
            "The Fall of Lord Konda // Fragment of Konda",
            "Fragment of Konda",
            (1, 3),
            Keywords::DEFENDER,
        ),
        (
            "Michiko's Reign of Truth // Portrait of Michiko",
            "Portrait of Michiko",
            (1, 1),
            Keywords::NONE,
        ),
        (
            "The Restoration of Eiganjo // Architect of Restoration",
            "Architect of Restoration",
            (3, 4),
            Keywords::VIGILANCE,
        ),
        (
            "Behold the Unspeakable // Vision of the Unspeakable",
            "Vision of the Unspeakable",
            (1, 1),
            Keywords::FLYING.union(Keywords::TRAMPLE),
        ),
        (
            "Inventive Iteration // Living Breakthrough",
            "Living Breakthrough",
            (3, 3),
            Keywords::FLYING,
        ),
        (
            "The Modern Age // Vector Glider",
            "Vector Glider",
            (2, 3),
            Keywords::FLYING,
        ),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Plains", Zone::Hand);
        let id = saga(&mut g, p.other(), front);
        let orig = g.object_ref(id);
        g.record_control(orig, p, None);
        chapter(&mut g, id, 3);
        settle(&mut g);
        assert_ne!(g.object_ref(id), orig, "{front}");
        let v = g.object_view(id);
        assert_eq!(v.name, back);
        assert_eq!(v.controller, p);
        assert_eq!(v.owner, p.other());
        assert!(g.is_creature(id));
        assert!(v.keywords.contains(keyword));
        assert_eq!(stats(&g, id), printed);
    }
}

#[test]
fn targeted_saga_chapters_check_types_control_and_mana_value() {
    let p = Player::P1;
    for (front, n, who) in [
        ("Befriending the Moths // Imperial Moth", 1, p),
        ("Befriending the Moths // Imperial Moth", 2, p),
        ("The Fall of Lord Konda // Fragment of Konda", 1, p.other()),
        (
            "Michiko's Reign of Truth // Portrait of Michiko",
            1,
            p.other(),
        ),
        (
            "Michiko's Reign of Truth // Portrait of Michiko",
            2,
            p.other(),
        ),
        ("Inventive Iteration // Living Breakthrough", 1, p.other()),
    ] {
        let mut g = scenario(p);
        let id = saga(&mut g, p, front);
        let victim = put(&mut g, who, "Hill Giant", Zone::Battlefield);
        let small = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
        chapter(&mut g, id, n);
        if front.starts_with("The Fall") {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(small),
                },
            );
        }
        target_card(&mut g, victim);
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        settle(&mut g);
        if front.starts_with("The Fall") {
            assert_eq!(g.object_view(victim).zone, Zone::Exile);
        } else if front.starts_with("Inventive") {
            assert_eq!(g.object_view(victim).zone, Zone::Hand);
        } else if front.starts_with("Michiko") {
            assert_eq!(stats(&g, victim), (5, 5));
        } else {
            assert_eq!(stats(&g, victim), (4, 4));
            assert!(g.object_view(victim).keywords.contains(Keywords::FLYING));
        }
    }
}
#[test]
fn chapters_handle_scry_life_hand_size_and_exact_graveyard_artifact() {
    let p = Player::P1;
    for (front, n) in [
        ("Era of Enlightenment // Hand of Enlightenment", 1),
        ("Era of Enlightenment // Hand of Enlightenment", 2),
        ("Behold the Unspeakable // Vision of the Unspeakable", 1),
        ("Behold the Unspeakable // Vision of the Unspeakable", 2),
        ("The Modern Age // Vector Glider", 1),
        ("The Modern Age // Vector Glider", 2),
        ("Inventive Iteration // Living Breakthrough", 2),
        ("The Restoration of Eiganjo // Architect of Restoration", 1),
        ("The Fall of Lord Konda // Fragment of Konda", 2),
    ] {
        let mut g = scenario(p);
        let id = saga(&mut g, p, front);
        let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, p, "Plains", Zone::Library);
        if front.starts_with("The Fall") {
            g.record_control(g.object_ref(creature), p, None);
        }
        chapter(&mut g, id, n);
        pair(&mut g);
        match (front.split(" //").next().unwrap(), n) {
            ("Era of Enlightenment", 1) => {
                assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 2)
            }
            ("Era of Enlightenment", 2) => assert_eq!(g.state.players[p.index()].life, 22),
            ("Behold the Unspeakable", 1) => assert_eq!(stats(&g, creature), (1, 3)),
            ("Behold the Unspeakable", 2) => {
                assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 4)
            }
            ("The Modern Age", _) => {
                if g.object_view(card).zone == Zone::Hand {
                    act(&mut g, Action::Discard { card });
                }
                assert_eq!(g.object_view(card).zone, Zone::Graveyard);
            }
            ("Inventive Iteration", _) => assert_eq!(g.object_view(card).zone, Zone::Hand),
            ("The Restoration of Eiganjo", _) => {
                act(&mut g, Action::ChooseSearch { card });
                act(&mut g, Action::FinishSearch);
                assert_eq!(g.object_view(card).zone, Zone::Hand);
            }
            _ => assert_eq!(g.object_view(creature).controller, p.other()),
        }
    }
}

#[test]
fn restoration_can_discard_the_same_permanent_it_returns_and_architect_makes_a_spirit() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = saga(
        &mut g,
        p,
        "The Restoration of Eiganjo // Architect of Restoration",
    );
    let hand = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let spare = put(&mut g, p, "Island", Zone::Hand);
    let illegal = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    chapter(&mut g, id, 2);
    pair(&mut g);
    let saved = g.snapshot();
    act(&mut g, Action::DeclineEffectPayment);
    assert_eq!(g.object_view(hand).zone, Zone::Hand);
    g.restore(&saved).unwrap();
    act(&mut g, Action::Discard { card: hand });
    assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(illegal),
        },
    );
    assert_eq!(g.object_view(spare).zone, Zone::Hand);
    target_card(&mut g, hand);
    settle(&mut g);
    assert!(g.on_battlefield(hand));
    assert!(g.object_view(hand).tapped);
    chapter(&mut g, id, 3);
    settle(&mut g);
    g.state.objects[id as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: id });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    assert!(
        g.state
            .objects
            .iter()
            .enumerate()
            .any(|(i, o)| o.is_token() && g.has_subtype(i as CardId, "Spirit"))
    );
}

#[test]
fn living_breakthrough_remembers_the_cast_spells_value_after_the_spell_has_resolved() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = saga(&mut g, p, "Inventive Iteration // Living Breakthrough");
    chapter(&mut g, id, 3);
    settle(&mut g);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let two = put(&mut g, p.other(), "Disenchant", Zone::Hand);
    let one = put(&mut g, p.other(), "Shock", Zone::Hand);
    put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    cast(&mut g, bear, None);
    settle(&mut g);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: two });
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: one })
    );
}
