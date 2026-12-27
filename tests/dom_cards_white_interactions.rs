//! Paid costs and linked effects from the Dominaria white and artifact cards.
use super::dom_cards_white_basics::{
    P, advance_to_choice, pass_pair, pay_activation, start_activation, target_card,
};
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn mana_total(game: &Game, player: Player) -> u32 {
    game.state.players[player.index()].mana.into_iter().sum()
}

fn declare_attack(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

#[test]
fn baird_collects_attack_mana_and_gideons_reproach_hits_the_participant() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let nonparticipant = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let baird = put(
        &mut game,
        P.other(),
        "Baird, Steward of Argive",
        Zone::Battlefield,
    );
    let instant = put(&mut game, P.other(), "Gideon's Reproach", Zone::Hand);
    let before = mana_total(&game, P);
    assert!(game.keywords(baird).contains(Keywords::VIGILANCE));
    declare_attack(&mut game, attacker);
    choose(&mut game, |action| {
        matches!(action, Action::PayAttackCost { .. })
    });
    assert_eq!(mana_total(&game, P), before - 1);
    if game.actor() == Some(P) {
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::AnnounceCast { card: instant });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(nonparticipant),
        },
    );
    target_card(&mut game, attacker);
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(nonparticipant).zone, Zone::Battlefield);
}

#[test]
fn bodyguard_chooses_one_entry_creature_and_sacrifices_for_that_exact_recipient() {
    let mut game = scenario(P);
    let bodyguard = put(&mut game, P, "Dauntless Bodyguard", Zone::Hand);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let decoy = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let chosen = game.object_ref(recipient);
    cast(&mut game, bodyguard, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(chosen),
        },
    );
    settle(&mut game);
    pay_activation(&mut game, bodyguard, 0, None);
    assert_eq!(game.object_view(bodyguard).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(game.keywords(recipient).contains(Keywords::INDESTRUCTIBLE));
    assert!(!game.keywords(decoy).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn archaeologist_and_kicked_elephant_choose_the_same_own_artifact_for_different_events() {
    for name in ["Daring Archaeologist", "Excavation Elephant"] {
        let mut game = scenario(P);
        let creature = put(&mut game, P, name, Zone::Hand);
        let artifact = put(&mut game, P, "Short Sword", Zone::Graveyard);
        let opposing = put(&mut game, P.other(), "Short Sword", Zone::Graveyard);
        let kicked = name == "Excavation Elephant";
        if kicked {
            act(&mut game, Action::AnnounceCast { card: creature });
            act(&mut game, Action::ChooseKicker { pay: true });
            pay(&mut game);
        } else {
            cast(&mut game, creature, None);
        }
        advance_to_choice(&mut game, |pending| {
            matches!(pending, Pending::Targets { .. })
        });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(opposing),
            },
        );
        target_card(&mut game, artifact);
        finish_targets(&mut game);
        if !kicked {
            advance_to_choice(&mut game, |pending| {
                matches!(pending, Pending::EffectOptional { .. })
            });
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        settle(&mut game);
        assert_eq!(game.object_view(artifact).zone, Zone::Hand);
        if !kicked {
            cast(&mut game, artifact, None);
            settle(&mut game);
            assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
        }
    }
}

#[test]
fn guardians_return_another_owned_historic_permanent_and_teshar_returns_a_small_creature() {
    let mut game = scenario(P);
    let guardian = put(&mut game, P, "Guardians of Koilos", Zone::Hand);
    let land = put(&mut game, P, "Boseiju, Who Endures", Zone::Battlefield);
    let ordinary = put(&mut game, P, "Forest", Zone::Battlefield);
    cast(&mut game, guardian, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ordinary),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(guardian),
        },
    );
    target_card(&mut game, land);
    finish_targets(&mut game);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::EffectOptional { .. })
    });
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    let teshar = put(
        &mut game,
        P,
        "Teshar, Ancestor's Apostle",
        Zone::Battlefield,
    );
    let large = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let small = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut game, P, "Mox Amber", Zone::Hand);
    assert!(game.keywords(teshar).contains(Keywords::FLYING));
    cast(&mut game, spell, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    target_card(&mut game, small);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
}

#[test]
fn howling_golem_draws_for_both_seats_when_it_attacks_or_blocks() {
    for blocking in [false, true] {
        let mut game = scenario(P);
        let golem = put(
            &mut game,
            if blocking { P.other() } else { P },
            "Howling Golem",
            Zone::Battlefield,
        );
        let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        declare_attack(&mut game, if blocking { bear } else { golem });
        if blocking {
            pass_pair(&mut game);
            act(
                &mut game,
                Action::Block {
                    blocker: golem,
                    attacker: bear,
                },
            );
            act(&mut game, Action::FinishBlockers);
        }
        settle(&mut game);
        for player in [P, P.other()] {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn forebears_blade_reattaches_after_death_and_shield_prevents_only_its_bearers_damage() {
    let mut game = scenario(P);
    let blade = put(&mut game, P, "Forebear's Blade", Zone::Battlefield);
    let shield = put(&mut game, P, "Shield of the Realm", Zone::Battlefield);
    let bearer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let new_bearer = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    pay_activation(&mut game, blade, 0, Some(bearer));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (5, 2));
    assert!(
        game.keywords(bearer)
            .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
    );
    pay_activation(&mut game, shield, 0, Some(new_bearer));
    settle(&mut game);
    let shock = put(&mut game, P.other(), "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(new_bearer)));
    settle(&mut game);
    assert_eq!(game.object_view(new_bearer).damage, 0);
    let shock = put(&mut game, P.other(), "Shock", Zone::Hand);
    if game.actor() == Some(P) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, shock, Some(Target::Card(bearer)));
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    target_card(&mut game, new_bearer);
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bearer).zone, Zone::Graveyard);
    assert_eq!(
        game.object_view(blade).attached_to,
        Some(game.object_ref(new_bearer))
    );
    assert_eq!(stats(&game, new_bearer), (6, 3));
}

#[test]
fn healing_grace_chooses_its_source_separately_from_the_spell_target() {
    let mut game = scenario(P);
    let grace = put(&mut game, P, "Healing Grace", Zone::Hand);
    let attacker = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let target = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let life = game.state.players[P.index()].life;
    cast(&mut game, grace, Some(Target::Card(target)));
    pass_pair(&mut game);
    let source = game.object_ref(attacker);
    act(&mut game, Action::ChooseDamageSource { source });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, life + 3);
    let shields = game.observe(P).chosen_source_shields.unwrap();
    assert_eq!(shields[0].chosen, DamageSourceRef::Object(source));
    let limit = shields[0].limit.unwrap();
    assert_eq!(limit.remaining, 3);
    assert_eq!(limit.recipient.target, Target::Card(target));
}

#[test]
fn replicator_pays_only_during_historic_resolution_to_create_its_copy() {
    let mut game = scenario(P);
    let replicator = put(&mut game, P, "Mishra's Self-Replicator", Zone::Battlefield);
    let artifact = put(&mut game, P, "Mox Amber", Zone::Hand);
    cast(&mut game, artifact, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::ResolutionMana { .. })
    });
    let before = mana_total(&game, P);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut game);
    assert_eq!(mana_total(&game, P), before - 1);
    let token = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.is_token())
        .unwrap();
    assert_eq!(token.card, game.object_view(replicator).card);
    assert_eq!(stats(&game, token.id), (2, 2));
}

#[test]
fn spirit_discards_historic_and_the_gateway_places_a_legendary_land_without_casting() {
    let mut game = scenario(P);
    let spirit = put(&mut game, P, "Sanctum Spirit", Zone::Battlefield);
    let gateway = put(&mut game, P, "Thran Temporal Gateway", Zone::Battlefield);
    let historic = put(&mut game, P, "Jousting Lance", Zone::Hand);
    let ordinary = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let legal_land = put(&mut game, P, "Boseiju, Who Endures", Zone::Hand);
    let historic_sorcery = put(&mut game, P, "Urza's Ruinous Blast", Zone::Hand);
    start_activation(&mut game, spirit, 0);
    let object = game.object_ref(ordinary);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(historic);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(historic).zone, Zone::Graveyard);
    assert!(
        game.keywords(spirit)
            .contains(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE))
    );
    pay_activation(&mut game, gateway, 0, None);
    pass_pair(&mut game);
    let view = game.observe(P).effect_choice.unwrap();
    let object = game.object_ref(legal_land);
    assert!(view.candidates.contains(&object));
    assert!(!view.candidates.contains(&game.object_ref(historic_sorcery)));
    assert!(game.observe(P.other()).effect_choice.is_none());
    choose(
        &mut game,
        |action| matches!(action, Action::PutHandPermanent { object: selected } if *selected == object),
    );
    settle(&mut game);
    assert_eq!(game.object_view(legal_land).zone, Zone::Battlefield);
    assert!(!game.state.players[P.index()].turn_facts.historic_spell_cast);
}

#[test]
fn tragic_poet_returns_an_owned_saga_and_teferis_sentinel_counts_the_planeswalker_subtype() {
    let mut game = scenario(P);
    let poet = put(&mut game, P, "Tragic Poet", Zone::Battlefield);
    let sentinel = put(&mut game, P, "Teferi's Sentinel", Zone::Battlefield);
    let saga = put(&mut game, P, "History of Benalia", Zone::Graveyard);
    let nonteferi = put(&mut game, P, "Karn, Scion of Urza", Zone::Battlefield);
    game.add_counter(nonteferi, CounterKind::Loyalty, 5);
    assert_eq!(stats(&game, sentinel), (2, 6));
    let teferi = put(&mut game, P, "Teferi, Hero of Dominaria", Zone::Battlefield);
    game.add_counter(teferi, CounterKind::Loyalty, 4);
    assert_eq!(stats(&game, sentinel), (6, 6));
    pay_activation(&mut game, poet, 0, Some(saga));
    assert_eq!(game.object_view(poet).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Hand);
    game.move_object(teferi, Zone::Graveyard);
    assert_eq!(stats(&game, sentinel), (2, 6));
}

#[test]
fn tome_draws_then_exiles_the_eligible_historic_card_or_requires_a_discard() {
    for pay_eligible in [false, true] {
        let mut game = scenario(P);
        let tome = put(&mut game, P, "Urza's Tome", Zone::Battlefield);
        let historic = put(&mut game, P, "Mox Amber", Zone::Graveyard);
        let ordinary = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        let drawn = put(&mut game, P, "Plains", Zone::Library);
        pay_activation(&mut game, tome, 0, None);
        pass_pair(&mut game);
        assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        let object = game.object_ref(ordinary);
        reject(&mut game, Action::Sacrifice { object });
        if pay_eligible {
            let object = game.object_ref(historic);
            act(&mut game, Action::Sacrifice { object });
            assert_eq!(game.object_view(historic).zone, Zone::Exile);
            assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        } else {
            act(&mut game, Action::DeclineEffectPayment);
            act(&mut game, Action::Discard { card: drawn });
            assert_eq!(game.object_view(historic).zone, Zone::Graveyard);
            assert_eq!(game.object_view(drawn).zone, Zone::Graveyard);
        }
        settle(&mut game);
    }
}
#[test]
fn sorcerers_wand_taps_the_bearer_and_deals_the_printed_one_or_two_as_its_damage() {
    for (name, expected) in [("Grizzly Bears", 1), ("Tolarian Scholar", 2)] {
        let mut game = scenario(P);
        let wand = put(&mut game, P, "Sorcerer's Wand", Zone::Battlefield);
        let bearer = put(&mut game, P, name, Zone::Battlefield);
        let not_a_target = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        pay_activation(&mut game, wand, 1, Some(bearer));
        settle(&mut game);
        let grantor = game.object_ref(wand);
        let life = game.state.players[P.other().index()].life;
        act(
            &mut game,
            Action::AnnounceAttachedAbility {
                grantor,
                ability: 0,
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(not_a_target),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(P.other()),
            },
        );
        finish_targets(&mut game);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert!(game.object_view(bearer).tapped);
        assert!(!game.object_view(wand).tapped);
        settle(&mut game);
        assert_eq!(game.state.players[P.other().index()].life, life - expected);
    }
}

#[test]
fn canonical_gilded_lotus_short_sword_dub_and_invoke_the_divine_resolve_their_printed_effects() {
    let mut game = scenario(P);
    let lotus = put(&mut game, P, "Gilded Lotus", Zone::Battlefield);
    let sword = put(&mut game, P, "Short Sword", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let dub = put(&mut game, P, "Dub", Zone::Hand);
    let invoke = put(&mut game, P, "Invoke the Divine", Zone::Hand);
    let white_before = game.state.players[P.index()].mana[0];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == lotus && *production == [3, 0, 0, 0, 0, 0]),
    );
    assert_eq!(game.state.players[P.index()].mana[0], white_before + 3);
    pay_activation(&mut game, sword, 0, Some(creature));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (3, 3));
    cast(&mut game, dub, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (5, 5));
    assert!(game.has_subtype(creature, "Knight"));
    assert!(game.keywords(creature).contains(Keywords::FIRST_STRIKE));
    let life = game.state.players[P.index()].life;
    cast(&mut game, invoke, Some(Target::Card(lotus)));
    settle(&mut game);
    assert_eq!(game.object_view(lotus).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, life + 4);
}

#[test]
fn canonical_knight_of_grace_and_lyra_use_live_color_and_subtype() {
    let mut game = scenario(P.other());
    let knight = put(&mut game, P, "Knight of Grace", Zone::Battlefield);
    let lyra = put(&mut game, P, "Lyra Dawnbringer", Zone::Battlefield);
    let angel = put(&mut game, P, "Serra Angel", Zone::Battlefield);
    assert_eq!(stats(&game, knight), (2, 2));
    assert!(game.keywords(knight).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&game, lyra), (5, 5));
    assert!(
        game.keywords(lyra).contains(
            Keywords::FLYING
                .union(Keywords::FIRST_STRIKE)
                .union(Keywords::LIFELINK)
        )
    );
    assert_eq!(stats(&game, angel), (5, 5));
    assert!(game.keywords(angel).contains(Keywords::LIFELINK));
    put(&mut game, P.other(), "Dread Shade", Zone::Battlefield);
    assert_eq!(stats(&game, knight), (3, 2));
    let removal = put(&mut game, P.other(), "Eviscerate", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: removal });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(knight),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(angel)
    }));
}

#[test]
fn canonical_juggernaut_cannot_decline_an_available_attack_or_be_blocked_by_a_wall() {
    let mut game = scenario(P);
    let juggernaut = put(&mut game, P, "Juggernaut", Zone::Battlefield);
    let wall = put(&mut game, P.other(), "Amaranthine Wall", Zone::Battlefield);
    let bear = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: juggernaut });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: wall,
            attacker: juggernaut,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: bear,
            attacker: juggernaut,
        },
    );
}
