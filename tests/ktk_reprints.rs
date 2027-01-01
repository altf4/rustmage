//! Khans interactions involving cards shared with earlier catalogues.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn weave_fate_triggers_only_its_casters_prowess_before_each_private_draw_pair() {
    let mut g = scenario(Q);
    let prowess_creatures = [
        ("Jeskai Student", 1, 3, false),
        ("Jeskai Windscout", 2, 1, true),
        ("Riverwheel Aerialists", 4, 5, true),
        ("Bloodfire Expert", 3, 1, false),
    ]
    .map(|(name, power, toughness, flying)| {
        (
            put(&mut g, Q, name, Zone::Battlefield),
            power,
            toughness,
            flying,
        )
    });
    let opposing = put(&mut g, P, "Jeskai Student", Zone::Battlefield);
    let check = |g: &Game, bonus: i128| {
        for (id, power, toughness, flying) in prowess_creatures {
            assert_eq!(stats(g, id), (power + bonus, toughness + bonus));
            assert_eq!(g.keywords(id).contains(Keywords::FLYING), flying);
        }
        assert_eq!(stats(g, opposing), (1, 3));
    };
    let creature = put(&mut g, Q, "Mardu Hateblade", Zone::Hand);
    cast(&mut g, creature, None);
    settle(&mut g);
    check(&g, 0);
    g.begin_step(Step::End);
    pass_pair(&mut g);
    assert_eq!(g.state.active, P);

    for bonus in [1, 2] {
        let spell = put(&mut g, Q, "Weave Fate", Zone::Hand);
        let drawn = ["Island", "Swamp"].map(|name| put(&mut g, Q, name, Zone::Library));
        g.state.players[Q.index()].mana = [0, 1, 0, 0, 0, 3];
        act(&mut g, Action::Pass);
        cast(&mut g, spell, None);
        assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
        for _ in 0..4 {
            if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
                break;
            }
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
        assert_eq!(g.state.stack.len(), 5);
        for _ in 0..4 {
            pass_pair(&mut g);
        }
        check(&g, bonus);
        assert_eq!(g.top_library_card(Q), Some(drawn[1]));
        assert_eq!(g.object_view(spell).zone, Zone::Stack);
        pass_pair(&mut g);
        let caster = g.observe(Q);
        let opponent = g.observe(P);
        for id in drawn {
            assert!(
                caster
                    .objects
                    .iter()
                    .any(|o| o.id == id && o.zone == Zone::Hand)
            );
            assert!(!opponent.objects.iter().any(|o| o.id == id));
            assert!(!opponent.known_hand.contains(&g.object_ref(id)));
        }
        assert_eq!(g.hand_count(Q), 2 * bonus as usize);
    }
    g.finish_cleanup();
    check(&g, 0);
}

fn block(g: &mut Game, attacker: CardId, blocker: CardId) {
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    pass_pair(g);
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    pass_pair(g);
    act(g, Action::Block { blocker, attacker });
    act(g, Action::FinishBlockers);
}

#[test]
fn awaken_the_bear_tramples_for_more_when_mardu_hateblade_pays_for_deathtouch() {
    let mut root = scenario(P);
    let attacker = put(&mut root, P, "Mardu Hateblade", Zone::Battlefield);
    let blocker = put(&mut root, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut root, P, "Awaken the Bear", Zone::Hand);
    block(&mut root, attacker, blocker);
    root.state.players[P.index()].mana = [0, 0, 0, 0, 1, 2];
    cast(&mut root, spell, Some(Target::Card(attacker)));
    settle(&mut root);
    assert_eq!(stats(&root, attacker), (4, 4));
    assert!(root.keywords(attacker).contains(Keywords::TRAMPLE));

    let activate = Action::AnnounceActivate {
        card: attacker,
        ability: 0,
        counter_payment: Counters::default(),
    };
    root.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut root, activate.clone());
    for (deathtouch, lethal) in [(false, 3), (true, 1)] {
        let mut g = root.clone();
        if deathtouch {
            g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 0];
            act(&mut g, activate.clone());
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        }
        assert_eq!(
            g.keywords(attacker).contains(Keywords::DEATHTOUCH),
            deathtouch
        );
        pass_pair(&mut g);
        if g.state.pending == Pending::Damage {
            act(
                &mut g,
                Action::AssignDamage {
                    target: Target::Card(blocker),
                    amount: lethal,
                },
            );
        }
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
        assert_eq!(g.object_view(attacker).damage, 3);
        assert_eq!(
            g.state.players[Q.index()].life,
            if deathtouch { 17 } else { 19 }
        );
        g.finish_cleanup();
        assert_eq!(stats(&g, attacker), (1, 1));
        assert!(!g.keywords(attacker).contains(Keywords::DEATHTOUCH));
        assert!(!g.keywords(attacker).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn debilitating_injury_shrinks_only_its_host_and_dies_with_a_two_toughness_host() {
    let mut g = scenario(Q);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let aura = put(&mut g, Q, "Debilitating Injury", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    for target in [giant, bear] {
        let mut branch = g.clone();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        pay(&mut branch);
        settle(&mut branch);
        if target == bear {
            assert_eq!(branch.object_view(bear).zone, Zone::Graveyard);
            assert_eq!(branch.object_view(aura).zone, Zone::Graveyard);
        } else {
            assert_eq!(
                branch.object_view(aura).attached_to,
                Some(branch.object_ref(giant))
            );
            assert_eq!(stats(&branch, giant), (1, 1));
            assert_eq!(stats(&branch, bear), (2, 2));
            let erase = put(&mut branch, Q, "Erase", Zone::Hand);
            cast(&mut branch, erase, Some(Target::Card(aura)));
            settle(&mut branch);
            assert_eq!(branch.object_view(aura).zone, Zone::Exile);
        }
        assert_eq!(stats(&branch, giant), (3, 3));
    }
}

#[test]
fn dutiful_return_accepts_zero_to_two_distinct_creatures_and_rechecks_incarnations() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Dutiful Return", Zone::Hand);
    let first = put(&mut g, P, "Mardu Hateblade", Zone::Graveyard);
    let second = put(&mut g, P, "Jeskai Student", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Jeskai Student", Zone::Graveyard);
    let noncreature = put(&mut g, P, "Weave Fate", Zone::Graveyard);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(foreign));
    reject(&mut g, target(noncreature));
    for (count, stale) in [(0, false), (1, false), (2, false), (2, true)] {
        let mut branch = g.clone();
        if count > 0 {
            act(&mut branch, target(first));
            reject(&mut branch, target(first));
        }
        if count == 2 {
            act(&mut branch, target(second));
        }
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        pay(&mut branch);
        if stale {
            branch.move_object(first, Zone::Exile);
            branch.move_object(first, Zone::Graveyard);
        }
        settle(&mut branch);
        for (id, returned) in [(first, count > 0 && !stale), (second, count == 2)] {
            assert_eq!(
                branch.object_view(id).zone,
                if returned {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn raid_survives_the_attackers_death_and_rush_of_battle_includes_the_new_warrior() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Mardu Hateblade", Zone::Battlefield);
    let ally = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Mardu Hateblade", Zone::Battlefield);
    let storm = put(&mut g, P, "Arrow Storm", Zone::Hand);
    let mut before = g.clone();
    cast(&mut before, storm, Some(Target::Player(Q)));
    settle(&mut before);
    assert_eq!(before.state.players[Q.index()].life, 16);

    block(&mut g, attacker, blocker);
    for _ in 0..3 {
        pass_pair(&mut g);
    }
    assert_eq!(g.state.step, Step::Main2);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
    g.state.players[P.index()].mana = [8; 6];
    cast(&mut g, storm, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 15);

    let chief = put(&mut g, P, "Mardu Hordechief", Zone::Hand);
    cast(&mut g, chief, None);
    settle(&mut g);
    let token = g
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.is_token() && row.has_subtype("Warrior"))
        .unwrap()
        .id;
    let rush = put(&mut g, P, "Rush of Battle", Zone::Hand);
    cast(&mut g, rush, None);
    settle(&mut g);
    assert_eq!(stats(&g, token), (3, 2));
    assert_eq!(stats(&g, chief), (4, 4));
    assert_eq!(stats(&g, ally), (4, 3));
    assert_eq!(stats(&g, enemy), (1, 1));
    for id in [token, chief, ally, enemy] {
        assert_eq!(
            g.keywords(id).contains(Keywords::LIFELINK),
            id == token || id == chief
        );
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, token), (1, 1));
    assert!(!g.keywords(token).contains(Keywords::LIFELINK));
}

#[test]
fn lens_of_clarity_remembers_a_morph_only_for_its_current_incarnation() {
    let mut g = scenario(Q);
    let lens = put(&mut g, P, "Lens of Clarity", Zone::Battlefield);
    let morph = put(&mut g, Q, "Den Protector", Zone::Hand);
    put(&mut g, Q, "Segmented Krotiq", Zone::Hand);
    act(&mut g, Action::AnnounceMorph { card: morph });
    pay(&mut g);
    assert_eq!(g.observe(P).face_down_spells[0].underlying, None);
    settle(&mut g);
    let view = g.observe(P);
    assert_eq!(
        view.known_library_top[P.index()].unwrap().card,
        Card::Forest
    );
    assert!(g.observe(Q).known_library_top[P.index()].is_none());
    let first = view.face_down_permanents[0];
    let den = Card::from_name("Den Protector").unwrap();
    assert_eq!(first.underlying, Some(den));

    let destroy = put(&mut g, Q, "Naturalize", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(lens)));
    settle(&mut g);
    assert_eq!(g.object_view(lens).zone, Zone::Graveyard);
    assert_eq!(g.observe(P).face_down_permanents[0].underlying, Some(den));
    let bounce = put(&mut g, Q, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(first.object.card)));
    settle(&mut g);
    let card = g
        .observe(Q)
        .objects
        .into_iter()
        .find(|row| row.zone == Zone::Hand && row.card == den)
        .unwrap()
        .id;
    act(&mut g, Action::AnnounceMorph { card });
    pay(&mut g);
    settle(&mut g);
    let second = g.observe(P).face_down_permanents[0];
    assert_ne!(first.object, second.object);
    assert_eq!(second.underlying, None);
    assert_eq!(g.observe(Q).face_down_permanents[0].underlying, Some(den));
}
