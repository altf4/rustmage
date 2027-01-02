//! Exact source shields and public hand information during triggered resolutions.
use crate::{
    flows::{advance, attack, checkpoint, choose_targets},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventChosenSourceDamageThisTurn],
    ),
    ..CardRules::EMPTY
};
const SPY: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::RevealRandomHandCard(PlayerSet::DamagedPlayer)],
    )],
    ..CardRules::EMPTY
};
const FILTER: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::RevealTargetHandExileKindsOfColors {
            kinds: CREATURE_KIND,
            colors: colors::GREEN | colors::WHITE,
        }],
    }],
    ..CardRules::EMPTY
};

fn hit(g: &mut Game, source: DamageSource, targets: &[Target], preventable: bool) {
    let events: Vec<_> = targets
        .iter()
        .map(|&target| DamageEvent {
            source,
            target,
            amount: 2,
            preventable,
            combat: false,
        })
        .collect();
    g.apply_damage_batch(&events);
    g.advance_replacements(true);
}

#[test]
fn a_waiting_death_ability_exposes_the_departed_spell_as_a_source() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &SHIELD)]);
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Hill Giant", Battlefield);
    let blood = put(&mut g, P, "Searing Blood", Hand);
    let shield = put(&mut g, P, "Shock", Hand);
    let finish = put(&mut g, P, "Lightning Strike", Hand);
    cast(&mut g, blood, Some(Target::Card(body)));
    let source = g.object_ref(blood);
    settle(&mut g);
    assert_eq!(g.object_view(body).damage, 2);
    assert_eq!(g.object_view(blood).zone, Graveyard);
    let later = g.object_ref(blood);
    assert_ne!(source, later);
    let mut control = g.clone();
    cast(&mut control, finish, Some(Target::Card(body)));
    settle(&mut control);
    assert_eq!(control.state.players[1].life, 17);
    cast(&mut g, shield, None);
    passes(&mut g);
    reject(&mut g, Action::ChooseDamageSource { source: later });
    let choice = Action::ChooseDamageSource { source };
    assert!(g.legal_actions().contains(&choice));
    branch(&mut g, choice);
    settle(&mut g);
    cast(&mut g, finish, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Graveyard);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn a_waiting_death_ability_omits_the_unwatched_fighter() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &SHIELD)]);
    let mut g = scenario(P);
    let fighter = put(&mut g, P, "Bear Cub", Battlefield);
    let incidental = g.object_ref(fighter);
    let watched = put(&mut g, Q, "Hill Giant", Battlefield);
    let fight = put(&mut g, P, "Time to Feed", Hand);
    act(&mut g, Action::AnnounceCast { card: fight });
    choose_targets(&mut g, &[Target::Card(watched), Target::Card(fighter)]);
    pay(&mut g);
    let source = g.object_ref(fight);
    settle(&mut g);
    assert_eq!(g.object_view(fighter).zone, Graveyard);
    assert_eq!(g.object_view(watched).damage, 2);

    for filtered in [false, true] {
        let mut line = g.clone();
        if filtered {
            let card = put(&mut line, P, "Circle of Protection: Green", Battlefield);
            act(
                &mut line,
                Action::AnnounceActivate {
                    card,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            pay(&mut line);
        } else {
            let shield = put(&mut line, P, "Shock", Hand);
            cast(&mut line, shield, None);
        }
        passes(&mut line);
        let choices = line.observe(P).damage_source_choice.unwrap().candidates;
        assert!(choices.contains(&source));
        assert_eq!(choices.contains(&g.object_ref(watched)), !filtered);
        assert!(!choices.contains(&incidental));
        reject(&mut line, Action::ChooseDamageSource { source: incidental });
        branch(&mut line, Action::ChooseDamageSource { source });
        settle(&mut line);
        let removal = put(&mut line, P, "Lightning Strike", Hand);
        cast(&mut line, removal, Some(Target::Card(watched)));
        settle(&mut line);
        assert_eq!(line.object_view(watched).zone, Graveyard);
        assert_eq!(line.state.players[0].life, 23);
    }
}

#[test]
fn turn_shield_follows_a_permanent_spell_and_prevents_every_recipient_until_cleanup() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &SHIELD)]);
    let mut g = scenario(P);
    let body = put(&mut g, P, "Bear Cub", Hand);
    let victim = put(&mut g, Q, "Hill Giant", Battlefield);
    let hidden = put(&mut g, Q, "Island", Hand);
    let spell = put(&mut g, P, "Shock", Hand);
    cast(&mut g, body, None);
    let source = g.object_ref(body);
    cast(&mut g, spell, None);
    passes(&mut g);
    let choice = g.observe(P).damage_source_choice.unwrap();
    assert!(choice.all_recipients && choice.through_end_of_turn);
    assert!(g.observe(Q).damage_source_choice.is_none());
    let wrong = g.object_ref(hidden);
    reject(&mut g, Action::ChooseDamageSource { source: wrong });
    branch(&mut g, Action::ChooseDamageSource { source });
    settle(&mut g);
    let public = g.observe(Q).chosen_source_shields.unwrap();
    assert_eq!(public[0].chosen, DamageSourceRef::Object(source));
    assert_eq!(public[0].permanent, Some(g.object_ref(body)));
    let dealer = g.damage_source(body);
    let recipients = [Target::Player(P), Target::Player(Q), Target::Card(victim)];
    hit(&mut g, dealer, &recipients, true);
    hit(&mut g, dealer, &recipients, true);
    assert_eq!(g.object_view(victim).damage, 0);
    assert_eq!(g.state.players[P.index()].life, 20);
    assert_eq!(g.state.players[Q.index()].life, 20);
    hit(&mut g, dealer, &[Target::Player(Q)], false);
    hit(&mut g, dealer, &[Target::Player(Q)], true);
    assert_eq!(g.state.players[Q.index()].life, 18);

    let mut cleanup = g.clone();
    cleanup.finish_cleanup();
    assert!(cleanup.observe(P).chosen_source_shields.is_none());
    g.move_object(body, Exile);
    g.move_object(body, Battlefield);
    let fresh = g.damage_source(body);
    hit(&mut g, fresh, &[Target::Player(P)], true);
    hit(&mut g, dealer, &[Target::Player(P)], true);
    assert_eq!(g.state.players[P.index()].life, 18);
}

#[test]
fn each_combat_hit_reveals_one_random_card_and_restores_the_rng_and_public_evidence() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &SPY)]);
    for n in [0, 1, 2, 6] {
        let mut g = scenario(P);
        let source = spawn(&mut g, P, Card::HillGiant, Battlefield);
        let cards: Vec<_> = (0..n)
            .map(|i| put(&mut g, Q, if i == 0 { "Island" } else { "Swamp" }, Hand))
            .collect();
        if n == 2 {
            for &id in &cards {
                g.remember_public_hand(g.object_ref(id));
            }
        }
        attack(&mut g, source);
        for remaining in [17, 14] {
            advance(&mut g, |g| {
                g.state.players[Q.index()].life == remaining && !g.state.stack.is_empty()
            });
            let mut expected = g.clone();
            let mut sample = Vec::new();
            expected.select_random_hand_cards(Q, 1, &mut sample);
            let mut known = g.observe(P).known_hand;
            if let Some(&id) = sample.first() {
                let object = g.object_ref(id);
                if !known.contains(&object) {
                    known.push(object);
                }
            }
            act(&mut g, Action::Pass);
            assert!(g.observe(P).zone_reveals.is_empty());
            let before = g.snapshot();
            branch(&mut g, Action::Pass);
            let after = g.snapshot();
            assert_eq!(g.state.rng, expected.state.rng);
            for viewer in [P, Q] {
                let view = g.observe(viewer);
                assert_eq!(view.known_hand, known);
                assert_eq!(view.zone_reveals.len(), sample.len());
                if let Some(&id) = sample.first() {
                    let hit = view.zone_reveals[0];
                    assert_eq!(
                        (hit.card, hit.from, hit.owner),
                        (g.object_view(id).card, Hand, Q)
                    );
                }
            }
            for &id in &cards {
                assert_eq!(g.object_view(id).zone, Hand);
                assert_eq!(
                    g.observe(P).objects.iter().any(|o| o.id == id),
                    known.contains(&g.object_ref(id))
                );
            }
            g.restore(&before).unwrap();
            act(&mut g, Action::Pass);
            assert_eq!(g.snapshot(), after);
        }
        if let Some(revealed) = g.observe(P).known_hand.first().copied() {
            // A public return supplies fresh evidence. A hidden return cannot
            // inherit the knowledge of the previous hand incarnation.
            for (via, public) in [(Zone::Library, false), (Exile, true)] {
                let mut child = g.clone();
                child.move_object(revealed.card, via);
                child.move_object(revealed.card, Hand);
                let fresh = child.object_ref(revealed.card);
                assert_ne!(fresh, revealed);
                let view = child.observe(P);
                assert!(!view.known_hand.contains(&revealed));
                assert_eq!(view.known_hand.contains(&fresh), public);
                assert_eq!(view.objects.iter().any(|o| o.id == fresh.card), public);
            }
        }
    }
}

fn trigger_reveal(g: &mut Game) {
    let source = spawn(g, P, Card::HillGiant, Hand);
    cast(g, source, None);
    checkpoint(
        g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(g, &[Target::Player(Q)]);
    assert!(g.observe(P).known_hand.is_empty());
    g.move_object(source, Graveyard);
    passes(g);
}

#[test]
fn public_hand_exile_requires_a_matching_kind_and_any_matching_color_after_source_departure() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &FILTER)]);
    let mut g = scenario(P);
    let legal =
        ["Grizzly Bears", "Serra Angel", "Wilt-Leaf Liege"].map(|name| put(&mut g, Q, name, Hand));
    let wrong = ["Giant Growth", "Pacifism", "Sengir Vampire", "Forest"]
        .map(|name| put(&mut g, Q, name, Hand));
    let own = put(&mut g, P, "Bear Cub", Hand);
    let mut no_match = g.clone();
    for id in legal {
        no_match.move_object(id, Graveyard);
    }
    trigger_reveal(&mut no_match);
    settle(&mut no_match);
    assert!(no_match.observe(P).hand_choice.is_none());
    for id in wrong {
        assert!(
            no_match
                .observe(P)
                .known_hand
                .contains(&no_match.object_ref(id))
        );
        assert_eq!(no_match.object_view(id).zone, Hand);
    }

    trigger_reveal(&mut g);
    let offered = g.observe(P).hand_choice.unwrap();
    assert_eq!(offered.required, 1);
    assert!(!offered.optional);
    assert_eq!(offered.candidates, legal.map(|id| g.object_ref(id)));
    assert!(g.observe(Q).hand_choice.is_none());
    for viewer in [P, Q] {
        let observed = g.observe(viewer);
        for id in legal.into_iter().chain(wrong) {
            assert!(observed.known_hand.contains(&g.object_ref(id)));
        }
    }
    reject(&mut g, Action::ChooseHandCard { object: None });
    for id in wrong.into_iter().chain([own]) {
        let object = Some(g.object_ref(id));
        reject(&mut g, Action::ChooseHandCard { object });
    }
    for choice in legal {
        let mut child = g.clone();
        let object = Some(g.object_ref(choice));
        branch(&mut child, Action::ChooseHandCard { object });
        settle(&mut child);
        for id in legal {
            assert_eq!(
                child.object_view(id).zone,
                if choice == id { Exile } else { Hand }
            );
            assert_eq!(g.object_view(id).zone, Hand);
        }
    }
}

#[test]
fn wide_hand_and_damage_source_menus_validate_the_last_choice_in_linear_work() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &SHIELD), (Card::HillGiant, &FILTER)]);
    for width in [4, 40, 171] {
        let mut g = scenario(P);
        let mut add_pair = || {
            let hand = put(&mut g, Q, "Grizzly Bears", Hand);
            put(&mut g, Q, "Giant Growth", Hand);
            let permanent = put(&mut g, Q, "Bear Cub", Battlefield);
            (g.object_ref(hand), g.object_ref(permanent))
        };
        for _ in 1..width {
            add_pair();
        }
        let (hand, permanent) = add_pair();
        let mut h = g.clone();
        trigger_reveal(&mut h);
        let spell = put(&mut g, P, "Shock", Hand);
        cast(&mut g, spell, None);
        passes(&mut g);
        for (root, wanted, wrong) in [
            (
                g,
                Action::ChooseDamageSource { source: permanent },
                Action::ChooseDamageSource { source: hand },
            ),
            (
                h,
                Action::ChooseHandCard { object: Some(hand) },
                Action::ChooseHandCard {
                    object: Some(permanent),
                },
            ),
        ] {
            let limit = 256 + 64 * root.state.objects.len();
            Game::limit_next_legality_check(limit);
            let menu = root.legal_action_space();
            assert!(!menu.manual_actions);
            let at = menu.choices.iter().position(|a| a == &wanted).unwrap();
            let mut raw = root.clone();
            let mut indexed = root.clone();
            Game::limit_next_legality_check(limit);
            reject(&mut raw, wrong);
            Game::limit_next_legality_check(limit);
            act(&mut raw, wanted);
            Game::limit_next_legality_check(limit);
            indexed.apply_index(P, root.revision(), at).unwrap();
            assert_eq!(raw.snapshot(), indexed.snapshot());
        }
    }
}
