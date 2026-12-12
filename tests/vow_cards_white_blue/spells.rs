use super::*;
fn cleave(g: &mut Game, id: CardId, x: Option<u32>, target: Option<CardId>) {
    act(
        g,
        Action::AnnounceCleave {
            card: id,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    if let Some(value) = x {
        act(g, Action::ChooseX { value });
    }
    if let Some(id) = target {
        target_card(g, id);
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
    settle(g);
}

#[test]
fn arm_the_cathars_assigns_three_distinct_bonuses_and_vigilance() {
    let p = Player::P0;
    for skip in [false, true] {
        let mut g = scenario(p);
        let card = put(&mut g, p, "Arm the Cathars", Zone::Hand);
        let [a, b, c] = [p, p.other(), p].map(|o| put(&mut g, o, "Bear Cub", Zone::Battlefield));
        act(&mut g, Action::AnnounceCast { card });
        target_card(&mut g, a);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(a),
            },
        );
        if skip {
            act(&mut g, Action::FinishTargets);
        } else {
            target_card(&mut g, b);
        }
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(a),
            },
        );
        target_card(&mut g, c);
        pay(&mut g);
        settle(&mut g);
        for (id, vigilant, bonus) in [
            (a, true, 3),
            (b, !skip, if skip { 0 } else { 2 }),
            (c, true, 1),
        ] {
            assert_eq!(stats(&g, id), (2 + bonus, 2 + bonus));
            assert_eq!(
                g.object_view(id).keywords.contains(Keywords::VIGILANCE),
                vigilant
            );
        }
    }
}

#[test]
fn cleaved_retribution_and_alchemists_retrieval_expand_their_legal_targets() {
    let p = Player::P1;
    for (name, zone) in [
        ("Fierce Retribution", Zone::Graveyard),
        ("Alchemist's Retrieval", Zone::Hand),
    ] {
        for alternate in [false, true] {
            let mut g = scenario(p);
            let victim = put(
                &mut g,
                if alternate { p.other() } else { p },
                "Bear Cub",
                Zone::Battlefield,
            );
            let card = put(&mut g, p, name, Zone::Hand);
            if name == "Fierce Retribution" && !alternate {
                reject(&mut g, Action::AnnounceCast { card });
                begin_attack(&mut g, &[victim]);
            }
            if alternate {
                if name == "Alchemist's Retrieval" {
                    reject(&mut g, Action::AnnounceCast { card });
                }
                cleave(&mut g, card, None, Some(victim));
            } else {
                cast(&mut g, card, Some(Target::Card(victim)));
                settle(&mut g);
            }
            assert_eq!(g.object_view(victim).zone, zone);
        }
    }
}

#[test]
fn lantern_flare_counts_creatures_or_uses_the_paid_x_on_both_instructions() {
    let p = Player::P1;
    for alternate in [false, true] {
        let mut g = scenario(p);
        for _ in 0..2 {
            put(&mut g, p, "Bear Cub", Zone::Battlefield);
        }
        let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, p, "Lantern Flare", Zone::Hand);
        let amount = if alternate {
            cleave(&mut g, card, Some(1), Some(target));
            1
        } else {
            cast(&mut g, card, Some(Target::Card(target)));
            settle(&mut g);
            2
        };
        assert_eq!(g.state.players[p.index()].life, 20 + amount);
        assert_eq!(g.object_view(target).damage, amount);
    }
}

#[test]
fn inspired_idea_reduces_hand_size_only_on_its_printed_route() {
    let p = Player::P0;
    for alternate in [false, true] {
        let mut g = scenario(p);
        let idea = put(&mut g, p, "Inspired Idea", Zone::Hand);
        if alternate {
            cleave(&mut g, idea, None, None);
        } else {
            cast(&mut g, idea, None);
            settle(&mut g);
        }
        assert_eq!(g.maximum_hand_size(p), Some(if alternate { 7 } else { 4 }));
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    }
}

#[test]
fn lunar_rejection_bounces_a_wolf_or_a_werewolf_and_draws() {
    let p = Player::P0;
    for (name, alternate) in [("Ambush Wolf", false), ("Bear Cub", true)] {
        let mut g = scenario(p);
        let target = put(&mut g, p.other(), name, Zone::Battlefield);
        let spell = put(&mut g, p, "Lunar Rejection", Zone::Hand);
        if alternate {
            reject(&mut g, Action::AnnounceCast { card: spell });
            cleave(&mut g, spell, None, Some(target));
        } else {
            cast(&mut g, spell, Some(Target::Card(target)));
            settle(&mut g);
        }
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.object_view(target).zone, Zone::Hand);
    }
}

#[test]
fn piercing_light_damages_a_combatant_and_scries() {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Piercing Light", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    begin_attack(&mut g, &[attacker]);
    cast(&mut g, spell, Some(Target::Card(attacker)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let top = g.top_library_card(p);
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 1);
    assert!(g.observe(p.other()).library_choice.is_none());
    choose(&mut g, |a| {
        matches!(
            a,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Bottom,
                ..
            }
        )
    });
    settle(&mut g);
    assert_ne!(g.top_library_card(p), top);
    assert_eq!(g.object_view(attacker).damage, 2);
}
