//! Reused keyword behavior, triggered events and alternative payments in the Pauper pool.
use crate::flows::{
    advance, announce_activation, apply_raw_and_index, choose_targets, resolve, start_step, tokens,
};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

pub(super) fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn pay_activation(
    g: &mut Game,
    id: CardId,
    slot: u16,
    payment: Mana,
    target: Option<Target>,
) {
    g.state.players[P.index()].mana = payment;
    announce_activation(g, id, slot);
    if let Some(choice) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseActivationCost { .. }))
    {
        act(g, choice);
    }
    if let Some(t) = target {
        choose_targets(g, &[t]);
    }
    act(g, Action::PayCosts { payment });
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

// Announce targets in order when their triggers are put on the stack, then
// resolve the remaining effects. Optional effects are taken on this path.
pub(super) fn triggered(g: &mut Game, targets: &[Target]) {
    g.prepare_triggers();
    let mut remaining = targets.iter();
    let mut next = remaining.next();
    for _ in 0..60 {
        if g.state.pending == Pending::Priority {
            if g.state.stack.is_empty()
                && g.state.pending_triggers.is_empty()
                && g.state.resolving.is_none()
            {
                assert!(next.is_none(), "missing trigger for {next:?}");
                return;
            }
            act(g, Action::Pass);
            continue;
        }
        let actions = g.legal_actions();
        if let Some(&target) = next
            && actions.contains(&Action::ChooseTarget { target })
        {
            act(g, Action::ChooseTarget { target });
            next = remaining.next();
            continue;
        }
        let a = actions
            .into_iter()
            .find(|a| {
                matches!(
                    a,
                    Action::PutTrigger { .. }
                        | Action::FinishTargets
                        | Action::ChooseOptional { accept: true }
                        | Action::Sacrifice { .. }
                        | Action::Discard { .. }
                        | Action::ChooseEffectObject { .. }
                        | Action::ChooseHandCard { object: Some(_) }
                )
            })
            .unwrap_or_else(|| {
                panic!(
                    "unexpected decision {:?} aiming at {next:?}",
                    g.state.pending
                )
            });
        act(g, a);
    }
    panic!("trigger resolution did not settle")
}

#[test]
fn creature_bodies_retain_printed_keywords_and_types() {
    let base = scenario(P);
    for &(name, p, t, kw) in PRINTED {
        let card = Card::from_name(name).unwrap();
        assert!(card.is_supported() && !card.is_standard_legal(), "{name}");
        assert_eq!(card.effect(), Effect::Creature(p, t), "{name}");
        assert_eq!(card.keywords(), kw, "{name}");
        if kw.contains(Keywords::CHANGELING) {
            let mut g = base.clone();
            let id = put(&mut g, P, name, Zone::Hand);
            assert!(
                g.has_subtype(id, "Sliver") && g.has_subtype(id, "Wizard"),
                "{name}"
            );
            cast(&mut g, id, None);
            settle(&mut g);
            assert!(
                g.has_subtype(id, "Dinosaur") && g.has_subtype(id, "Zombie"),
                "{name}"
            );
        }
    }
    for (name, opposing_color) in [
        ("Defender of Law", "Shock"),
        ("Cemetery Gate", "Murder"),
        ("Goblin Outlander", "Pacifism"),
        ("Rancid Rats", "Murder"),
    ] {
        let mut g = base.clone();
        let body = put(&mut g, P.other(), name, Zone::Battlefield);
        let spell = put(&mut g, P, opposing_color, Zone::Hand);
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: spell });
        let choice = Action::ChooseTarget {
            target: Target::Card(body),
        };
        if name == "Rancid Rats" {
            act(&mut g, choice);
        } else {
            reject(&mut g, choice);
        }
    }
}

#[test]
fn alternate_hybrid_costs_preserve_generic_mana() {
    for (name, first, second, count, generic) in [
        ("Gravelgill Axeshark", 1, 2, 1, 4),
        ("Grazing Kelpie", 4, 1, 1, 3),
        ("Harvest Gwyllion", 0, 2, 2, 2),
        ("Oona's Gatewarden", 1, 2, 1, 0),
        ("Rendclaw Trow", 2, 4, 1, 2),
        ("Safehold Elite", 4, 0, 1, 1),
        ("Scuzzback Marauders", 3, 4, 1, 4),
        ("Scuzzback Scrapper", 3, 4, 1, 0),
        ("Trapjaw Kelpie", 4, 1, 2, 4),
    ] {
        for primary in 0..=count {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            let mut payment = [0, 0, 0, 0, 0, generic];
            payment[first] = primary;
            payment[second] = count - primary;
            g.state.players[P.index()].mana = payment;
            act(&mut g, Action::AnnounceCast { card });
            let choices = g.observe(P).cost_choices;
            assert_eq!(choices.len(), 1, "{name}");
            act(
                &mut g,
                Action::ChooseSpellCost {
                    cost: choices[0].index,
                },
            );
            act(&mut g, Action::PayCosts { payment });
            settle(&mut g);
            assert!(g.on_battlefield(card), "{name}");
        }
    }
}

#[test]
fn prowess_bodies_grow_only_for_our_noncreature_spells() {
    for name in ["Dragon Bell Monk", "Whirlwind Adept"] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let spell = put(&mut g, P, "Bear Cub", Zone::Hand);
        let trick = put(&mut g, P, "Opt", Zone::Hand);
        let before = stats(&g, id);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(stats(&g, id), before);
        cast(&mut g, trick, None);
        pass_pair(&mut g);
        assert_eq!(stats(&g, id), (before.0 + 1, before.1 + 1));
    }
}

#[test]
fn extort_offers_white_black_or_decline() {
    for name in [
        "Basilica Guards",
        "Basilica Screecher",
        "Kingpin's Pet",
        "Syndic of Tithes",
        "Tithe Drinker",
        // This Freeform case also covers the same ability on a non-Pauper card.
        "The Kingpin of Crime",
    ] {
        let mut g = scenario(P);
        put(&mut g, P, name, Zone::Battlefield);
        let spell = put(&mut g, P, "Ornithopter", Zone::Hand);
        cast(&mut g, spell, None);
        pass_pair(&mut g);
        for payment in [[1, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0], [0; 6]] {
            let mut branch = g.clone();
            let paid = payment != [0; 6];
            let a = if paid {
                Action::PayResolutionMana { payment }
            } else {
                Action::DeclineResolutionMana
            };
            apply_raw_and_index(&mut branch, a);
            settle(&mut branch);
            assert_eq!(
                branch.state.players[P.index()].life,
                20 + i128::from(paid),
                "{name}"
            );
            assert_eq!(
                branch.state.players[P.other().index()].life,
                20 - i128::from(paid),
                "{name}"
            );
        }
    }
}

#[test]
fn improvise_can_tap_a_fresh_artifact_to_pay_generic_mana() {
    for name in [
        "Bastion Inventor",
        "Foundry Assembler",
        "Sweatworks Brawler",
    ] {
        let mut g = scenario(P);
        let helper = put(&mut g, P, "Ornithopter", Zone::Hand);
        cast(&mut g, helper, None);
        settle(&mut g);
        let id = put(&mut g, P, name, Zone::Hand);
        let (mut payment, generic) = Card::from_name(name).unwrap().cost();
        payment[5] = generic - 1;
        g.state.players[P.index()].mana = payment;
        act(&mut g, Action::AnnounceCast { card: id });
        act(&mut g, Action::BeginImprovise);
        let object = g.object_ref(helper);
        apply_raw_and_index(&mut g, Action::ChooseImproviser { object });
        act(&mut g, Action::PayCosts { payment });
        settle(&mut g);
        assert!(
            g.object_view(helper).tapped && g.on_battlefield(id),
            "{name}"
        );
    }
}

#[test]
fn sunburst_counts_distinct_colors_paid() {
    for (name, payment) in [
        ("Suntouched Myr", [1, 2, 0, 0, 0, 0]),
        ("Skyreach Manta", [0, 0, 2, 1, 0, 2]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        g.state.players[P.index()].mana = payment;
        cast(&mut g, id, None);
        settle(&mut g);
        assert_eq!(stats(&g, id), (2, 2));
        assert_eq!(g.object_view(id).counters.plus_one, 2);
    }
}

#[test]
fn cascade_offers_a_cheaper_spell_before_the_creature_resolves() {
    for name in ["Annoyed Altisaur", "Boarding Party", "Maelstrom Colossus"] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        let small = put(&mut g, P, "Bear Cub", Zone::Library);
        let land = put(&mut g, P, "Island", Zone::Library);
        cast(&mut g, id, None);
        pass_pair(&mut g);
        assert_eq!(g.object_view(small).zone, Zone::Exile, "{name}");
        assert_eq!(g.object_view(id).zone, Zone::Stack);
        let object = g.object_ref(small);
        apply_raw_and_index(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        if g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayCosts { .. }))
        {
            pay(&mut g);
        }
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        settle(&mut g);
        assert!(g.on_battlefield(small) && g.on_battlefield(id));
        assert_eq!(g.object_view(land).zone, Zone::Library);
    }
}

#[test]
fn madness_replaces_discard_and_offers_its_cost() {
    for (name, madness) in [
        ("Arrogant Wurm", [0, 0, 0, 0, 1, 2]),
        ("Reckless Wurm", [0, 0, 0, 1, 0, 2]),
        ("Kitchen Imp", [0, 0, 1, 0, 0, 0]),
        ("Twins of Maurer Estate", [0, 0, 1, 0, 0, 2]),
        ("Weirded Vampire", [0, 0, 1, 0, 0, 2]),
    ] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Seize the Spoils", Zone::Hand);
        let id = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        g.state.players[P.index()].mana = madness;
        pass_pair(&mut g);
        let object = g.object_ref(id);
        act(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        act(&mut g, Action::PayCosts { payment: madness });
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Madness
        );
        settle(&mut g);
        assert!(g.on_battlefield(id), "{name}");
    }
}

#[test]
fn devour_sacrifices_creatures_as_it_enters() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let spared = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let wurm = put(&mut g, P, "Gorger Wurm", Zone::Hand);
    cast(&mut g, wurm, None);
    pass_pair(&mut g);
    let object = g.object_ref(land);
    reject(&mut g, Action::ChooseEntryDevour { object });
    let object = g.object_ref(bear);
    act(&mut g, Action::ChooseEntryDevour { object });
    act(&mut g, Action::FinishEntryDevour);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert!(g.on_battlefield(spared));
    assert_eq!(stats(&g, wurm), (6, 6));
}

#[test]
fn battle_cry_pumps_only_other_attackers() {
    let mut g = scenario(P);
    let partisan = put(&mut g, P, "Loxodon Partisan", Zone::Battlefield);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    advance(&mut g, |game| game.state.pending == Pending::Attackers);
    for card in [partisan, attacker] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    resolve(&mut g);
    assert_eq!(stats(&g, partisan), (3, 4));
    assert_eq!(stats(&g, attacker), (3, 2));
    assert_eq!(stats(&g, idle), (2, 2));
}

#[test]
fn unearth_returns_each_creature_for_one_turn() {
    for (name, slot, payment) in [
        ("Dregscape Zombie", 0, [0, 0, 1, 0, 0, 0]),
        ("Etherium Abomination", 0, [0, 1, 1, 0, 0, 1]),
        ("Kathari Screecher", 0, [0, 1, 0, 0, 0, 2]),
        ("Viscera Dragger", 1, [0, 0, 1, 0, 0, 1]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Graveyard);
        pay_activation(&mut g, id, slot, payment, None);
        settle(&mut g);
        assert!(g.on_battlefield(id) && g.keywords(id).contains(Keywords::HASTE));
        assert!(g.object_view(id).exile_on_exit, "{name}");
        g.state.step = Step::Main2;
        pass_pair(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn embalm_exiles_the_card_and_makes_a_white_zombie_copy() {
    for (name, payment) in [
        ("Aven Initiate", [0, 1, 0, 0, 0, 6]),
        ("Sacred Cat", [1, 0, 0, 0, 0, 0]),
        ("Tah-Crop Skirmisher", [0, 1, 0, 0, 0, 3]),
        ("Unwavering Initiate", [1, 0, 0, 0, 0, 4]),
        ("Anointer Priest", [1, 0, 0, 0, 0, 3]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Graveyard);
        pay_activation(&mut g, id, 0, payment, None);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        settle(&mut g);
        let copy = g
            .state
            .objects
            .iter()
            .position(|o| o.zone == Zone::Battlefield && o.is_token())
            .unwrap() as CardId;
        let view = g.object_view(copy);
        assert_eq!(view.name, name);
        assert_eq!(view.colors, 1);
        assert_eq!(g.object_mana_value(copy), 0);
        assert!(view.has_subtype("Zombie"));
        assert_eq!(g.keywords(copy), Card::from_name(name).unwrap().keywords());
        if name == "Anointer Priest" {
            assert_eq!(g.state.players[P.index()].life, 21);
            g.state.players[P.index()].mana = [5; 6];
            for (spell, life) in [("Generous Ent", 21), ("Goblin Gathering", 23)] {
                let card = put(&mut g, P, spell, Zone::Hand);
                cast(&mut g, card, None);
                resolve(&mut g);
                assert_eq!(g.state.players[P.index()].life, life, "{spell}");
            }
        }
    }
}

#[test]
fn affinity_counts_only_the_correct_permanents_we_control() {
    for (name, permanent) in [
        ("Myr Enforcer", "Ornithopter"),
        ("Frogmite", "Ornithopter"),
        ("Steelfin Whale", "Ornithopter"),
        ("Oxidda Golem", "Mountain"),
        ("Razor Golem", "Plains"),
        ("Spire Golem", "Island"),
        ("Tangle Golem", "Forest"),
    ] {
        let mut g = scenario(P);
        put(&mut g, P, permanent, Zone::Battlefield);
        put(&mut g, P.other(), permanent, Zone::Battlefield);
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let id = put(&mut g, P, name, Zone::Hand);
        let (mut payment, generic) = Card::from_name(name).unwrap().cost();
        payment[5] = generic - 1;
        g.state.players[P.index()].mana = payment;
        act(&mut g, Action::AnnounceCast { card: id });
        let mut short = payment;
        short[5] -= 1;
        reject(&mut g, Action::PayCosts { payment: short });
        act(&mut g, Action::PayCosts { payment });
        settle(&mut g);
        assert!(g.on_battlefield(id), "{name}");
        if name == "Steelfin Whale" {
            g.state.objects[id as usize].tapped = true;
            let helper = put(&mut g, P, "Ornithopter", Zone::Hand);
            cast(&mut g, helper, None);
            settle(&mut g);
            assert!(!g.object_view(id).tapped);
        }
    }
}

#[test]
fn persist_returns_exactly_once_with_a_minus_counter() {
    for name in [
        "Gravelgill Axeshark",
        "Putrid Goblin",
        "Rendclaw Trow",
        "Safehold Elite",
        "Scuzzback Marauders",
        "Trapjaw Kelpie",
        "Obstinate Gargoyle",
        "Aerie Ouphes",
        "Grazing Kelpie",
        "Kithkin Spellduster",
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let (p, t) = stats(&g, id);
        if name == "Obstinate Gargoyle" {
            assert!(!g.keywords(id).contains(Keywords::FLYING));
        }
        g.move_object(id, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(g.object_view(id).counters.minus_one, 1, "{name}");
        assert_eq!(stats(&g, id), (p - 1, t - 1));
        if name == "Obstinate Gargoyle" {
            assert!(g.keywords(id).contains(Keywords::FLYING));
        }
        g.move_object(id, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn persist_activations_pay_sacrifice_and_remember_the_prior_creature() {
    for (name, target, zone, payment) in [
        (
            "Aerie Ouphes",
            "Shimmerscale Drake",
            Zone::Battlefield,
            [0; 6],
        ),
        (
            "Grazing Kelpie",
            "Island",
            Zone::Graveyard,
            [0, 1, 0, 0, 0, 0],
        ),
        (
            "Grazing Kelpie",
            "Island",
            Zone::Graveyard,
            [0, 0, 0, 0, 1, 0],
        ),
        (
            "Kithkin Spellduster",
            "Phyrexian Arena",
            Zone::Battlefield,
            [1, 0, 0, 0, 0, 1],
        ),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        let other = put(&mut g, P.other(), target, zone);
        pay_activation(&mut g, id, 0, payment, Some(Target::Card(other)));
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(g.object_view(id).counters.minus_one, 1, "{name}");
        match name {
            "Aerie Ouphes" => assert_eq!(g.object_view(other).damage, 3),
            "Grazing Kelpie" => assert_eq!(
                g.state.players[P.other().index()].library.first(),
                Some(&other)
            ),
            _ => assert_eq!(g.object_view(other).zone, Zone::Graveyard),
        }
    }
}

pub(super) fn pay_spell_route(g: &mut Game, card: CardId, payment: Mana) {
    g.state.players[P.index()].mana = payment;
    let mut direct = g.clone();
    apply_raw_and_index(
        &mut direct,
        Action::Cast {
            card,
            target: None,
            payment,
        },
    );
    act(g, Action::AnnounceCast { card });
    let mut colored = payment;
    let generic = colored[5];
    colored[5] = 0;
    let choice = g
        .observe(P)
        .cost_choices
        .into_iter()
        .find(|c| c.cost == ManaCost { colored, generic })
        .unwrap();
    act(g, Action::ChooseSpellCost { cost: choice.index });
    act(g, Action::PayCosts { payment });
    assert_eq!(
        direct.state.stack.last().unwrap().cast,
        g.state.stack.last().unwrap().cast
    );
    assert_eq!(direct.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn evoke_sacrifices_after_entry_and_preserves_the_other_trigger() {
    for (name, payment) in [
        ("Aethersnipe", [0, 2, 0, 0, 0, 1]),
        ("Faultgrinder", [0, 0, 0, 1, 0, 4]),
        ("Ingot Chewer", [0, 0, 0, 1, 0, 0]),
        ("Inner-Flame Acolyte", [0, 0, 0, 1, 0, 0]),
        ("Mournwhelk", [0, 0, 1, 0, 0, 3]),
        ("Mulldrifter", [0, 1, 0, 0, 0, 2]),
        ("Offalsnout", [0, 0, 1, 0, 0, 0]),
        ("Soul of Migration", [1, 0, 0, 0, 0, 3]),
        ("Spitebellows", [0, 0, 0, 2, 0, 1]),
        ("Walker of the Grove", [0, 0, 0, 0, 1, 4]),
        ("Wavesifter", [0, 1, 0, 0, 1, 0]),
        ("Wispmare", [1, 0, 0, 0, 0, 0]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        let other = match name {
            "Faultgrinder" => put(&mut g, P.other(), "Forest", Zone::Battlefield),
            "Ingot Chewer" => put(&mut g, P.other(), "Ornithopter", Zone::Battlefield),
            "Offalsnout" => put(&mut g, P.other(), "Bear Cub", Zone::Graveyard),
            "Wispmare" => put(&mut g, P.other(), "Phyrexian Arena", Zone::Battlefield),
            _ => put(&mut g, P.other(), "Bear Cub", Zone::Battlefield),
        };
        let first = put(&mut g, P.other(), "Plains", Zone::Hand);
        let second = put(&mut g, P.other(), "Island", Zone::Hand);
        let target = match name {
            "Mournwhelk" => vec![Target::Player(P.other())],
            "Mulldrifter" | "Soul of Migration" | "Walker of the Grove" | "Wavesifter" => vec![],
            _ => vec![Target::Card(other)],
        };
        pay_spell_route(&mut g, id, payment);
        assert!(g.state.stack.last().unwrap().cast.unwrap().evoked);
        triggered(&mut g, &target);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
        match name {
            "Aethersnipe" => assert_eq!(g.object_view(other).zone, Zone::Hand),
            "Inner-Flame Acolyte" => {
                assert_eq!(stats(&g, other), (4, 2));
                assert!(g.keywords(other).contains(Keywords::HASTE));
            }
            "Mournwhelk" => {
                for card in [first, second] {
                    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
                }
            }
            "Mulldrifter" => assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2),
            "Offalsnout" => assert_eq!(g.object_view(other).zone, Zone::Exile),
            "Soul of Migration" => {
                let birds = tokens(&g, P, Card::from_catalogue_id(5237));
                assert_eq!(birds.len(), 2);
                assert!(g.keywords(birds[0]).contains(Keywords::FLYING));
            }
            "Walker of the Grove" => {
                let elemental = tokens(&g, P, Card::from_catalogue_id(13275));
                assert_eq!(elemental.len(), 1);
                assert_eq!(stats(&g, elemental[0]), (4, 4));
                assert_eq!(g.object_view(elemental[0]).colors, 16);
            }
            "Wavesifter" => assert_eq!(tokens(&g, P, Card::from_catalogue_id(5296)).len(), 2),
            _ => assert_eq!(g.object_view(other).zone, Zone::Graveyard, "{name}"),
        }
    }
    let mut g = scenario(P);
    let normal = put(&mut g, P, "Mulldrifter", Zone::Hand);
    pay_spell_route(&mut g, normal, [0, 1, 0, 0, 0, 4]);
    resolve(&mut g);
    assert!(g.on_battlefield(normal));
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn cycling_discards_for_each_printed_price_and_draws_one() {
    for &(name, payment) in CYCLING {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        let draw = put(&mut g, P, "Island", Zone::Library);
        pay_activation(&mut g, id, 0, payment, None);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
        assert_eq!(g.object_view(draw).zone, Zone::Library);
        resolve(&mut g);
        assert_eq!(g.object_view(draw).zone, Zone::Hand);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    }
}

fn search_into_hand(g: &mut Game, found: CardId) {
    act(g, Action::ChooseSearch { card: found });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch);
    }
    assert_eq!(g.object_view(found).zone, Zone::Hand);
}

#[test]
fn typecycling_offers_only_matching_cards_and_reveals_the_result() {
    for &(name, slot, payment, kind) in TYPECYCLING {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        let good = match kind {
            "Wizard" => "Impostor of the Sixth Pride",
            "Basic" => "Plains",
            _ => kind,
        };
        let right = put(&mut g, P, good, Zone::Library);
        let wrong = put(&mut g, P, "Bear Cub", Zone::Library);
        pay_activation(&mut g, id, slot, payment, None);
        pass_pair(&mut g);
        reject(&mut g, Action::ChooseSearch { card: wrong });
        search_into_hand(&mut g, right);
        resolve(&mut g);
        assert_eq!(g.object_view(wrong).zone, Zone::Library);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn landcyclers_retain_entry_attack_and_activated_abilities() {
    for (name, count) in [("Generous Ent", 1), ("Orchard Strider", 2)] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, id, None);
        resolve(&mut g);
        assert_eq!(
            tokens(&g, P, Card::from_catalogue_id(5246)).len(),
            count,
            "{name}"
        );
    }
    for (name, target, zone, expected) in [
        (
            "Vedalken Aethermage",
            "Avian Changeling",
            Zone::Battlefield,
            Zone::Hand,
        ),
        ("Landscaper Colos", "Forest", Zone::Graveyard, Zone::Library),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Hand);
        let other = put(&mut g, P.other(), target, zone);
        cast(&mut g, id, None);
        triggered(&mut g, &[Target::Card(other)]);
        assert_eq!(g.object_view(other).zone, expected);
        if expected == Zone::Library {
            assert_eq!(
                g.state.players[P.other().index()].library.first(),
                Some(&other)
            );
        }
    }
    let mut g = scenario(P);
    let eagle = put(&mut g, P, "Eagles of the North", Zone::Hand);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut g, eagle, None);
    resolve(&mut g);
    assert_eq!(stats(&g, friend), (3, 2));
    assert!(g.keywords(friend).contains(Keywords::FIRST_STRIKE));
    assert!(g.keywords(eagle).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, foe), (2, 2));
    let mut g = scenario(P);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Oliphaunt", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card });
    act(&mut g, Action::FinishAttackers);
    triggered(&mut g, &[Target::Card(friend)]);
    assert_eq!(stats(&g, friend), (4, 2));
    assert!(g.keywords(friend).contains(Keywords::TRAMPLE));
    let mut g = scenario(P);
    let cougar = put(&mut g, P, "Chartooth Cougar", Zone::Battlefield);
    let before = stats(&g, cougar);
    pay_activation(&mut g, cougar, 1, [0, 0, 0, 1, 0, 0], None);
    resolve(&mut g);
    assert_eq!(stats(&g, cougar), (before.0 + 1, before.1));
    let card = put(&mut g, P, "Elvish Aberration", Zone::Battlefield);
    act(
        &mut g,
        Action::ActivateMana {
            card,
            ability: 1,
            payment: [0; 6],
            production: [0, 0, 0, 0, 3, 0],
            counter_payment: Counters::default(),
        },
    );
    assert!(g.object_view(card).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 3, 0]);
}

#[test]
fn spawn_on_cast_or_cycle_can_pay_for_mana_immediately() {
    for (name, payment) in [
        ("Drownyard Lurker", [0, 1, 0, 0, 0, 2]),
        ("Warped Tusker", [0, 0, 0, 0, 1, 2]),
    ] {
        for cycle in [false, true] {
            let mut g = scenario(P);
            let id = put(&mut g, P, name, Zone::Hand);
            if cycle {
                pay_activation(&mut g, id, 0, payment, None);
            } else {
                g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 7];
                cast(&mut g, id, None);
            }
            pass_pair(&mut g);
            let spawned = tokens(&g, P, Card::from_catalogue_id(13274));
            assert_eq!(spawned.len(), 1, "{name}");
            let card = spawned[0];
            assert_eq!(stats(&g, card), (0, 1));
            assert!(g.object_view(card).has_subtype("Spawn"));
            assert_eq!(
                g.object_view(id).zone,
                if cycle { Zone::Graveyard } else { Zone::Stack }
            );
            act(
                &mut g,
                Action::ActivateMana {
                    card,
                    ability: 0,
                    payment: [0; 6],
                    production: [0, 0, 0, 0, 0, 1],
                    counter_payment: Counters::default(),
                },
            );
            assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 0, 1]);
            assert!(!g.on_battlefield(card));
            resolve(&mut g);
            assert_eq!(g.on_battlefield(id), !cycle);
            assert_eq!(
                g.state.players[P.index()].cards_drawn_this_turn,
                if cycle { 1 } else { 0 }
            );
        }
    }
}

#[test]
fn sojourners_trigger_both_on_cycle_and_death() {
    for (index, name) in [
        "Bant Sojourners",
        "Esper Sojourners",
        "Grixis Sojourners",
        "Jund Sojourners",
        "Naya Sojourners",
    ]
    .into_iter()
    .enumerate()
    {
        for cycle in [false, true] {
            let mut g = scenario(P);
            let id = put(
                &mut g,
                P,
                name,
                if cycle { Zone::Hand } else { Zone::Battlefield },
            );
            let other = put(
                &mut g,
                P.other(),
                "Bear Cub",
                if index == 2 {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                },
            );
            if cycle {
                let mut payment = [0, 0, 0, 0, 0, 2];
                payment[index] = 1;
                pay_activation(&mut g, id, 0, payment, None);
            } else {
                g.move_object(id, Zone::Graveyard);
            }
            let targets = if index == 0 {
                vec![]
            } else {
                vec![Target::Card(other)]
            };
            triggered(&mut g, &targets);
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            assert_eq!(
                g.state.players[P.index()].cards_drawn_this_turn,
                if cycle { 1 } else { 0 }
            );
            match index {
                0 => assert_eq!(tokens(&g, P, Card::from_catalogue_id(5318)).len(), 1),
                1 => assert!(g.object_view(other).tapped),
                2 => assert_eq!(g.object_view(other).zone, Zone::Exile),
                3 => assert_eq!(g.object_view(other).damage, 1),
                _ => assert_eq!(g.object_view(other).counters.plus_one, 1),
            }
        }
    }
}

#[test]
fn gempalm_triggers_count_both_sides() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Impostor of the Sixth Pride", Zone::Battlefield);
    let b = put(
        &mut g,
        P.other(),
        "Impostor of the Sixth Pride",
        Zone::Battlefield,
    );
    let bear = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let avenger = put(&mut g, P, "Gempalm Avenger", Zone::Hand);
    let polluter = put(&mut g, P, "Gempalm Polluter", Zone::Hand);
    pay_activation(&mut g, avenger, 0, [1, 0, 0, 0, 0, 2], None);
    resolve(&mut g);
    for id in [a, b] {
        assert_eq!(stats(&g, id), (4, 2));
        assert!(g.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    assert_eq!(stats(&g, bear), (2, 2));
    pay_activation(&mut g, polluter, 0, [0, 0, 2, 0, 0, 0], None);
    triggered(&mut g, &[Target::Player(P.other())]);
    assert_eq!(g.state.players[P.other().index()].life, 18);
}

#[test]
fn tusker_can_search_before_drawing_the_cycling_card() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Krosan Tusker", Zone::Hand);
    let plains = put(&mut g, P, "Plains", Zone::Library);
    pay_activation(&mut g, id, 0, [0, 0, 0, 0, 1, 2], None);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    search_into_hand(&mut g, plains);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    resolve(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn cycling_effects_and_distinct_battlefield_abilities() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let cycle = put(&mut g, P, "Vizier of Tumbling Sands", Zone::Hand);
    let vizier = put(&mut g, P, "Vizier of Tumbling Sands", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    pay_activation(&mut g, cycle, 0, [0, 1, 0, 0, 0, 1], None);
    triggered(&mut g, &[Target::Card(land)]);
    assert!(!g.object_view(land).tapped);
    g.state.objects[land as usize].tapped = true;
    pay_activation(&mut g, vizier, 1, [0; 6], Some(Target::Card(land)));
    resolve(&mut g);
    assert!(g.object_view(vizier).tapped && !g.object_view(land).tapped);
    let aven = put(&mut g, P, "Windcaller Aven", Zone::Hand);
    pay_activation(&mut g, aven, 0, [0, 1, 0, 0, 0, 0], None);
    triggered(&mut g, &[Target::Card(vizier)]);
    assert!(g.keywords(vizier).contains(Keywords::FLYING));
    for cycle in [false, true] {
        let mut g = scenario(P);
        let cyclops = put(&mut g, P, "Quakefoot Cyclops", Zone::Hand);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let a = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
        let b = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
        let legal = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
        if cycle {
            pay_activation(&mut g, cyclops, 0, [0, 0, 0, 1, 0, 1], None);
            triggered(&mut g, &[Target::Card(a)]);
        } else {
            cast(&mut g, cyclops, None);
            triggered(&mut g, &[Target::Card(a), Target::Card(b)]);
        }
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        let block = |blocker| Action::Block { attacker, blocker };
        let actions = g.legal_actions();
        assert!(!actions.contains(&block(a)));
        assert_eq!(actions.contains(&block(b)), cycle);
        assert!(actions.contains(&block(legal)));
    }
}

#[test]
fn hybrid_cyclers_and_sandsprinter_on_the_battlefield() {
    let mut g = scenario(P);
    let hulk = put(&mut g, P, "Glassdust Hulk", Zone::Battlefield);
    let artifact = put(&mut g, P, "Ornithopter", Zone::Hand);
    cast(&mut g, artifact, None);
    resolve(&mut g);
    assert_eq!(stats(&g, hulk), (4, 5));
    assert!(g.keywords(hulk).contains(Keywords::CANT_BE_BLOCKED));
    let minotaur = put(&mut g, P, "Deadshot Minotaur", Zone::Hand);
    cast(&mut g, minotaur, None);
    triggered(&mut g, &[Target::Card(artifact)]);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    let carabid = put(&mut g, P, "Monstrous Carabid", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: carabid });
    act(&mut g, Action::FinishAttackers);
    let mut g = scenario(P);
    let id = put(&mut g, P, "Viashino Sandsprinter", Zone::Battlefield);
    start_step(&mut g, Step::End);
    resolve(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Hand);
}

#[rustfmt::skip]
const PRINTED: &[(&str, i32, i32, Keywords)] = &[
    ("Aerie Ouphes", 3, 3, Keywords::NONE),
    ("Aethersnipe", 4, 4, Keywords::NONE),
    ("Annoyed Altisaur", 6, 5, Keywords::REACH.union(Keywords::TRAMPLE)),
    ("Anointer Priest", 1, 3, Keywords::NONE),
    ("Arrogant Wurm", 4, 4, Keywords::TRAMPLE),
    ("Aven Initiate", 3, 2, Keywords::FLYING),
    ("Avian Changeling", 2, 2, Keywords::CHANGELING.union(Keywords::FLYING)),
    ("Bant Sojourners", 2, 4, Keywords::NONE),
    ("Barkhide Mauler", 4, 4, Keywords::NONE),
    ("Basilica Guards", 1, 4, Keywords::DEFENDER),
    ("Basilica Screecher", 1, 2, Keywords::FLYING),
    ("Bastion Inventor", 4, 4, Keywords::HEXPROOF),
    ("Boarding Party", 6, 3, Keywords::HASTE),
    ("Cemetery Gate", 0, 5, Keywords::DEFENDER.union(Keywords::PROTECTION_BLACK)),
    ("Changeling Sentinel", 3, 2, Keywords::CHANGELING.union(Keywords::VIGILANCE)),
    ("Chartooth Cougar", 4, 4, Keywords::NONE),
    ("Coast Watcher", 1, 1, Keywords::FLYING.union(Keywords::PROTECTION_GREEN)),
    ("Deadshot Minotaur", 3, 4, Keywords::NONE),
    ("Death Speakers", 1, 1, Keywords::PROTECTION_BLACK),
    ("Defender of Chaos", 2, 1, Keywords::FLASH.union(Keywords::PROTECTION_WHITE)),
    ("Defender of Law", 2, 1, Keywords::FLASH.union(Keywords::PROTECTION_RED)),
    ("Desert Cerodon", 6, 4, Keywords::NONE),
    ("Disciple of Grace", 1, 2, Keywords::PROTECTION_BLACK),
    ("Disciple of Law", 1, 2, Keywords::PROTECTION_RED),
    ("Disciple of Malice", 1, 2, Keywords::PROTECTION_WHITE),
    ("Dragon Bell Monk", 2, 2, Keywords::VIGILANCE),
    ("Dregscape Zombie", 2, 1, Keywords::NONE),
    ("Drownyard Lurker", 7, 7, Keywords::VIGILANCE),
    ("Duskrider Falcon", 1, 1, Keywords::FLYING.union(Keywords::PROTECTION_BLACK)),
    ("Eagles of the North", 3, 3, Keywords::FLYING),
    ("Elvish Aberration", 4, 5, Keywords::NONE),
    ("Enemy of the Guildpact", 4, 2, Keywords::PROTECTION_MULTICOLORED),
    ("Esper Sojourners", 2, 3, Keywords::NONE),
    ("Etherium Abomination", 4, 3, Keywords::NONE),
    ("Farbog Revenant", 1, 3, Keywords::SKULK.union(Keywords::LIFELINK)),
    ("Faultgrinder", 4, 4, Keywords::TRAMPLE),
    ("Foundry Assembler", 3, 3, Keywords::NONE),
    ("Freewind Falcon", 1, 1, Keywords::FLYING.union(Keywords::PROTECTION_RED)),
    ("Frogmite", 2, 2, Keywords::NONE),
    ("Furtive Homunculus", 2, 1, Keywords::SKULK),
    ("Galina's Knight", 2, 2, Keywords::PROTECTION_RED),
    ("Gempalm Avenger", 3, 5, Keywords::NONE),
    ("Gempalm Polluter", 4, 3, Keywords::NONE),
    ("Generous Ent", 5, 7, Keywords::REACH),
    ("Glassdust Hulk", 3, 4, Keywords::NONE),
    ("Goblin Outlander", 2, 2, Keywords::PROTECTION_WHITE),
    ("Gorger Wurm", 5, 5, Keywords::NONE),
    ("Granitic Titan", 5, 4, Keywords::MENACE),
    ("Gravelgill Axeshark", 3, 3, Keywords::NONE),
    ("Grazing Kelpie", 2, 3, Keywords::NONE),
    ("Grixis Sojourners", 4, 3, Keywords::NONE),
    ("Harvest Gwyllion", 2, 4, Keywords::WITHER),
    ("Hundroog", 4, 7, Keywords::NONE),
    ("Igneous Pouncer", 5, 1, Keywords::HASTE),
    ("Impostor of the Sixth Pride", 3, 1, Keywords::CHANGELING),
    ("Ingot Chewer", 3, 3, Keywords::NONE),
    ("Inner-Flame Acolyte", 2, 2, Keywords::NONE),
    ("Jund Sojourners", 3, 2, Keywords::NONE),
    ("Jungle Weaver", 5, 6, Keywords::REACH),
    ("Juvenile Gloomwidow", 1, 3, Keywords::REACH.union(Keywords::WITHER)),
    ("Kathari Screecher", 2, 2, Keywords::FLYING),
    ("Keeneye Aven", 2, 3, Keywords::FLYING),
    ("Kingpin's Pet", 2, 2, Keywords::FLYING),
    ("Kitchen Imp", 2, 2, Keywords::FLYING.union(Keywords::HASTE)),
    ("Kithkin Spellduster", 2, 3, Keywords::FLYING),
    ("Krosan Tusker", 6, 5, Keywords::NONE),
    ("Landscaper Colos", 4, 6, Keywords::NONE),
    ("Llanowar Knight", 2, 2, Keywords::PROTECTION_BLACK),
    ("Loxodon Partisan", 3, 4, Keywords::NONE),
    ("Lurching Rotbeast", 4, 2, Keywords::NONE),
    ("Macetail Hystrodon", 4, 4, Keywords::FIRST_STRIKE.union(Keywords::HASTE)),
    ("Maelstrom Colossus", 7, 7, Keywords::NONE),
    ("Moaning Wall", 0, 5, Keywords::DEFENDER),
    ("Monstrous Carabid", 4, 4, Keywords::NONE),
    ("Mournwhelk", 3, 3, Keywords::NONE),
    ("Mulldrifter", 2, 2, Keywords::FLYING),
    ("Myr Enforcer", 4, 4, Keywords::NONE),
    ("Nacatl Outlander", 2, 2, Keywords::PROTECTION_BLUE),
    ("Naya Sojourners", 5, 3, Keywords::NONE),
    ("Nightwind Glider", 2, 1, Keywords::FLYING.union(Keywords::PROTECTION_BLACK)),
    ("Noble Templar", 3, 6, Keywords::VIGILANCE),
    ("Obstinate Gargoyle", 2, 2, Keywords::NONE),
    ("Offalsnout", 2, 2, Keywords::FLASH),
    ("Oliphaunt", 6, 4, Keywords::TRAMPLE),
    ("Oona's Gatewarden", 2, 1, Keywords::DEFENDER.union(Keywords::FLYING).union(Keywords::WITHER)),
    ("Oraxid", 2, 3, Keywords::PROTECTION_RED),
    ("Orchard Strider", 6, 4, Keywords::NONE),
    ("Oxidda Golem", 3, 2, Keywords::HASTE),
    ("Pale Recluse", 4, 5, Keywords::REACH),
    ("Pendrell Drake", 2, 3, Keywords::FLYING),
    ("Putrid Goblin", 2, 2, Keywords::NONE),
    ("Quakefoot Cyclops", 4, 4, Keywords::NONE),
    ("Rampaging Hippo", 5, 6, Keywords::TRAMPLE),
    ("Rancid Rats", 1, 1, Keywords::SKULK.union(Keywords::DEATHTOUCH)),
    ("Razor Golem", 3, 4, Keywords::VIGILANCE),
    ("Reckless Wurm", 4, 4, Keywords::TRAMPLE),
    ("Rendclaw Trow", 2, 2, Keywords::WITHER),
    ("Repentant Blacksmith", 1, 2, Keywords::PROTECTION_RED),
    ("Ridge Rannet", 6, 4, Keywords::NONE),
    ("Rustrazor Butcher", 1, 2, Keywords::FIRST_STRIKE.union(Keywords::WITHER)),
    ("Sacred Cat", 1, 1, Keywords::LIFELINK),
    ("Safehold Elite", 2, 2, Keywords::NONE),
    ("Sanctum Plowbeast", 3, 6, Keywords::DEFENDER),
    ("Sandbar Merfolk", 1, 1, Keywords::NONE),
    ("Scuzzback Marauders", 5, 2, Keywords::TRAMPLE),
    ("Scuzzback Scrapper", 1, 1, Keywords::WITHER),
    ("Sea Sprite", 1, 1, Keywords::FLYING.union(Keywords::PROTECTION_RED)),
    ("Shimmerscale Drake", 3, 4, Keywords::FLYING),
    ("Shivan Zombie", 2, 2, Keywords::PROTECTION_WHITE),
    ("Shoreline Ranger", 3, 4, Keywords::FLYING),
    ("Sickle Ripper", 2, 1, Keywords::WITHER),
    ("Skyreach Manta", 0, 0, Keywords::FLYING),
    ("Smoldering Butcher", 4, 2, Keywords::WITHER),
    ("Soul of Migration", 2, 4, Keywords::FLYING),
    ("Spire Golem", 2, 4, Keywords::FLYING),
    ("Spitebellows", 6, 1, Keywords::NONE),
    ("Steelfin Whale", 3, 4, Keywords::NONE),
    ("Striped Riverwinder", 5, 5, Keywords::HEXPROOF),
    ("Suntouched Myr", 0, 0, Keywords::NONE),
    ("Sweatworks Brawler", 3, 3, Keywords::MENACE),
    ("Syndic of Tithes", 2, 2, Keywords::NONE),
    ("Tah-Crop Skirmisher", 2, 1, Keywords::NONE),
    ("Tangle Golem", 5, 4, Keywords::NONE),
    ("Thermal Glider", 2, 1, Keywords::FLYING.union(Keywords::PROTECTION_RED)),
    ("Tithe Drinker", 2, 1, Keywords::LIFELINK),
    ("Trapjaw Kelpie", 3, 3, Keywords::FLASH),
    ("Troll of Khazad-dûm", 6, 5, Keywords::MIN_THREE_BLOCKERS),
    ("Twins of Maurer Estate", 3, 5, Keywords::NONE),
    ("Universal Automaton", 1, 1, Keywords::CHANGELING),
    ("Unwavering Initiate", 3, 2, Keywords::VIGILANCE),
    ("Valeron Outlander", 2, 2, Keywords::PROTECTION_BLACK),
    ("Valley Rannet", 6, 3, Keywords::NONE),
    ("Vedalken Aethermage", 1, 2, Keywords::FLASH),
    ("Vedalken Outlander", 2, 2, Keywords::PROTECTION_RED),
    ("Venomous Changeling", 1, 3, Keywords::CHANGELING.union(Keywords::DEATHTOUCH)),
    ("Viashino Sandsprinter", 4, 1, Keywords::TRAMPLE.union(Keywords::HASTE)),
    ("Viscera Dragger", 3, 3, Keywords::NONE),
    ("Vizier of Tumbling Sands", 1, 3, Keywords::NONE),
    ("Vodalian Zombie", 2, 2, Keywords::PROTECTION_GREEN),
    ("Walker of the Grove", 7, 7, Keywords::NONE),
    ("Wall of Light", 1, 5, Keywords::DEFENDER.union(Keywords::PROTECTION_BLACK)),
    ("Warped Tusker", 6, 8, Keywords::REACH),
    ("Wasteland Scorpion", 2, 2, Keywords::DEATHTOUCH),
    ("Wavesifter", 3, 2, Keywords::FLYING),
    ("Weatherseed Faeries", 2, 1, Keywords::FLYING.union(Keywords::PROTECTION_RED)),
    ("Weirded Vampire", 3, 3, Keywords::NONE),
    ("Whirlwind Adept", 4, 2, Keywords::HEXPROOF),
    ("Wildslayer Elves", 3, 3, Keywords::WITHER),
    ("Windcaller Aven", 4, 3, Keywords::FLYING),
    ("Winged Shepherd", 3, 3, Keywords::FLYING.union(Keywords::VIGILANCE)),
    ("Wirewood Guardian", 6, 6, Keywords::NONE),
    ("Wispmare", 1, 3, Keywords::FLYING),
    ("Woodland Changeling", 2, 2, Keywords::CHANGELING),
    ("Yavimaya Barbarian", 2, 2, Keywords::PROTECTION_BLUE),
    ("Yoked Plowbeast", 5, 5, Keywords::NONE),
    ("Zombie Outlander", 2, 2, Keywords::PROTECTION_GREEN),
];

#[rustfmt::skip]
const CYCLING: &[(&str, Mana)] = &[
    ("Barkhide Mauler", [0, 0, 0, 0, 0, 2]),
    ("Countervailing Winds", [0, 0, 0, 0, 0, 2]),
    ("Deadshot Minotaur", [0, 0, 0, 1, 0, 0]),
    ("Deadshot Minotaur", [0, 0, 0, 0, 1, 0]),
    ("Desert Cerodon", [0, 0, 0, 1, 0, 0]),
    ("Disciple of Grace", [0, 0, 0, 0, 0, 2]),
    ("Disciple of Law", [0, 0, 0, 0, 0, 2]),
    ("Disciple of Malice", [0, 0, 0, 0, 0, 2]),
    ("Glassdust Hulk", [1, 0, 0, 0, 0, 0]),
    ("Glassdust Hulk", [0, 1, 0, 0, 0, 0]),
    ("Granitic Titan", [0, 0, 0, 0, 0, 2]),
    ("Hundroog", [0, 0, 0, 0, 0, 3]),
    ("Jungle Weaver", [0, 0, 0, 0, 0, 2]),
    ("Keeneye Aven", [0, 0, 0, 0, 0, 2]),
    ("Lurching Rotbeast", [0, 0, 1, 0, 0, 0]),
    ("Macetail Hystrodon", [0, 0, 0, 0, 0, 3]),
    ("Moaning Wall", [0, 0, 0, 0, 0, 2]),
    ("Monstrous Carabid", [0, 0, 1, 0, 0, 0]),
    ("Monstrous Carabid", [0, 0, 0, 1, 0, 0]),
    ("Pendrell Drake", [0, 0, 0, 0, 0, 2]),
    ("Rampaging Hippo", [0, 0, 0, 0, 0, 2]),
    ("Ridge Rannet", [0, 0, 0, 0, 0, 2]),
    ("Sandbar Merfolk", [0, 0, 0, 0, 0, 2]),
    ("Shimmerscale Drake", [0, 0, 0, 0, 0, 2]),
    ("Striped Riverwinder", [0, 1, 0, 0, 0, 0]),
    ("Viashino Sandsprinter", [0, 0, 0, 1, 0, 0]),
    ("Viscera Dragger", [0, 0, 0, 0, 0, 2]),
    ("Wasteland Scorpion", [0, 0, 0, 0, 0, 2]),
    ("Winged Shepherd", [1, 0, 0, 0, 0, 0]),
    ("Yoked Plowbeast", [0, 0, 0, 0, 0, 2]),
];

#[rustfmt::skip]
const TYPECYCLING: &[(&str, u16, Mana, &str)] = &[
    ("Chartooth Cougar", 0, [0, 0, 0, 0, 0, 2], "Mountain"),
    ("Eagles of the North", 0, [0, 0, 0, 0, 0, 1], "Plains"),
    ("Elvish Aberration", 0, [0, 0, 0, 0, 0, 2], "Forest"),
    ("Generous Ent", 0, [0, 0, 0, 0, 0, 1], "Forest"),
    ("Igneous Pouncer", 0, [0, 0, 0, 0, 0, 2], "Swamp"),
    ("Igneous Pouncer", 1, [0, 0, 0, 0, 0, 2], "Mountain"),
    ("Landscaper Colos", 0, [1, 0, 0, 0, 0, 1], "Basic"),
    ("Noble Templar", 0, [0, 0, 0, 0, 0, 2], "Plains"),
    ("Oliphaunt", 0, [0, 0, 0, 0, 0, 1], "Mountain"),
    ("Orchard Strider", 0, [0, 0, 0, 0, 1, 1], "Basic"),
    ("Pale Recluse", 0, [0, 0, 0, 0, 0, 2], "Forest"),
    ("Pale Recluse", 1, [0, 0, 0, 0, 0, 2], "Plains"),
    ("Sanctum Plowbeast", 0, [0, 0, 0, 0, 0, 2], "Plains"),
    ("Sanctum Plowbeast", 1, [0, 0, 0, 0, 0, 2], "Island"),
    ("Shoreline Ranger", 0, [0, 0, 0, 0, 0, 2], "Island"),
    ("Troll of Khazad-dûm", 0, [0, 0, 0, 0, 0, 1], "Swamp"),
    ("Valley Rannet", 0, [0, 0, 0, 0, 0, 2], "Mountain"),
    ("Valley Rannet", 1, [0, 0, 0, 0, 0, 2], "Forest"),
    ("Vedalken Aethermage", 0, [0, 0, 0, 0, 0, 3], "Wizard"),
    ("Wirewood Guardian", 0, [0, 0, 0, 0, 0, 2], "Forest"),
];
