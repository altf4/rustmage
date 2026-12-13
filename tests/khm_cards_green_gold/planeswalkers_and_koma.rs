use super::*;

fn finish_payment(g: &mut Game) {
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(g);
    }
}

fn loyalty(g: &mut Game, walker: CardId, ability: u16, target: Option<CardId>) {
    act(g, activation(walker, ability));
    if let Some(card) = target {
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    finish_payment(g);
    settle(g);
}

fn emblem(g: &Game, p: Player, id: u16) {
    for viewer in [p, p.other()] {
        assert!(
            g.observe(viewer)
                .objects
                .iter()
                .any(|o| o.zone == Zone::Command
                    && o.controller == p
                    && o.card == Card::from_catalogue_id(id))
        );
    }
}

#[test]
fn tyvar_grants_elf_mana_and_each_loyalty_branch_uses_the_printed_recipient_or_emblem() {
    let p = Player::P1;
    let mut g = scenario(p);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let walker = enter(&mut g, p, "Tyvar Kell");
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 3);
    let grantor = g.object_ref(walker);
    let tap = |card| Action::TapGrantedMana {
        card,
        grantor,
        production: [0, 0, 1, 0, 0, 0],
    };
    for card in [bear, other] {
        reject(&mut g, tap(card));
    }
    let black = g.state.players[p.index()].mana[2];
    act(&mut g, tap(elf));
    assert_eq!(g.state.players[p.index()].mana[2], black + 1);
    let mut plus = g.clone();
    act(&mut plus, activation(walker, 0));
    reject(
        &mut plus,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    assert!(plus.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(other)
    }));
    let mut none = plus.clone();
    act(&mut none, Action::FinishTargets);
    finish_payment(&mut none);
    settle(&mut none);
    assert!(none.object_view(elf).tapped);
    choose_target(&mut plus, Target::Card(elf));
    finish_payment(&mut plus);
    settle(&mut plus);
    assert_eq!(plus.counter_count(walker, CounterKind::Loyalty), 4);
    assert!(!plus.object_view(elf).tapped);
    assert_eq!(stats(&plus, elf), (2, 2));
    assert!(plus.keywords(elf).contains(Keywords::DEATHTOUCH));
    plus.finish_cleanup();
    assert!(!plus.keywords(elf).contains(Keywords::DEATHTOUCH));
    let mut zero = g.clone();
    loyalty(&mut zero, walker, 1, None);
    assert_eq!(zero.counter_count(walker, CounterKind::Loyalty), 3);
    let warrior = creature_tokens(&zero, p, 5310)[0].id;
    assert!(zero.has_subtype(warrior, "Elf") && zero.has_subtype(warrior, "Warrior"));
    reject(&mut g, activation(walker, 2));
    g.add_counter(walker, CounterKind::Loyalty, 3);
    loyalty(&mut g, walker, 2, None);
    emblem(&g, p, 9307);
    let ordinary = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, ordinary, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    let cast_elf = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    cast(&mut g, cast_elf, None);
    settle(&mut g);
    assert!(g.keywords(cast_elf).contains(Keywords::HASTE));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn kayas_granted_departure_belongs_to_the_creature_and_the_emblem_casts_owned_legendary_faces() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = enter(&mut g, p, "Kaya the Inexorable");
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    let victim = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let gear = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    g.create_tokens(p, Card::from_catalogue_id(5310), 1, false);
    let token = creature_tokens(&g, p, 5310)[0].id;
    let mut plus = g.clone();
    act(&mut plus, activation(walker, 0));
    reject(
        &mut plus,
        Action::ChooseTarget {
            target: Target::Card(token),
        },
    );
    choose_target(&mut plus, Target::Card(victim));
    finish_payment(&mut plus);
    settle(&mut plus);
    assert_eq!(plus.counter_count(walker, CounterKind::Loyalty), 6);
    assert_eq!(plus.counter_count(victim, CounterKind::Ghostform), 1);
    for exile in [false, true] {
        let mut hit = plus.clone();
        let removal = put(
            &mut hit,
            p,
            if exile { "Soul Partition" } else { "Shock" },
            Zone::Hand,
        );
        cast(&mut hit, removal, Some(Target::Card(victim)));
        settle(&mut hit);
        assert_eq!(hit.object_view(victim).zone, Zone::Hand);
        let flyer = creature_tokens(&hit, p.other(), 5342)[0].id;
        assert!(hit.keywords(flyer).contains(Keywords::FLYING));
        assert!(creature_tokens(&hit, p, 5342).is_empty());
    }
    let mut minus = g.clone();
    act(&mut minus, activation(walker, 1));
    reject(
        &mut minus,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    choose_target(&mut minus, Target::Card(gear));
    finish_payment(&mut minus);
    settle(&mut minus);
    assert_eq!(minus.object_view(gear).zone, Zone::Exile);
    assert_eq!(minus.counter_count(walker, CounterKind::Loyalty), 2);
    reject(&mut g, activation(walker, 2));
    g.add_counter(walker, CounterKind::Loyalty, 2);
    loyalty(&mut g, walker, 2, None);
    emblem(&g, p, 9305);
    let legend = Card::from_name("Toski, Bearer of Secrets").unwrap();
    let options = [Zone::Hand, Zone::Graveyard, Zone::Exile].map(|z| spawn(&mut g, p, legend, z));
    let foreign = spawn(&mut g, p.other(), legend, Zone::Exile);
    let ordinary = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    g.state.players[p.index()].mana = [0; 6];
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let free = |game: &Game, card| {
        let object = game.object_ref(card);
        let face = CastFace::Normal;
        match game.object_view(card).zone {
            Zone::Hand => Action::CastFreeDuringResolution { object, face },
            Zone::Graveyard | Zone::Exile => Action::CastExiledDuringResolution { object, face },
            zone => panic!("unexpected legendary cast origin {zone:?}"),
        }
    };
    let a = free(&g, options[0]);
    reach(&mut g, &a);
    for card in [foreign, ordinary] {
        let a = free(&g, card);
        reject(&mut g, a);
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    for card in options {
        let mut branch = g.clone();
        let origin = branch.object_view(card).zone;
        let a = free(&branch, card);
        act(&mut branch, a);
        finish_payment(&mut branch);
        let cast = branch.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (cast.origin, cast.method, cast.payment),
            (origin, CastMethod::Free, [0; 6])
        );
        if branch
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut branch, Action::FinishResolutionCasts);
        }
        settle(&mut branch);
        assert!(branch.on_battlefield(card));
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn niko_uses_cast_x_creates_shards_and_watches_the_target_for_noncombat_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let niko = put(&mut g, p, "Niko Aris", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: niko });
    for x in [0, 2] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseX { value: x });
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(creature_tokens(&branch, p, 5676).len(), x as usize);
        assert_eq!(branch.counter_count(niko, CounterKind::Loyalty), 3);
    }
    act(&mut g, Action::ChooseX { value: 1 });
    pay(&mut g);
    settle(&mut g);
    let mut shard = g.clone();
    loyalty(&mut shard, niko, 2, None);
    assert_eq!(shard.counter_count(niko, CounterKind::Loyalty), 2);
    assert_eq!(creature_tokens(&shard, p, 5676).len(), 2);
    let pinger = put(&mut g, p, "Thermo-Alchemist", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let mut plus = g.clone();
    act(&mut plus, activation(niko, 0));
    reject(
        &mut plus,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    choose_target(&mut plus, Target::Card(pinger));
    finish_payment(&mut plus);
    settle(&mut plus);
    assert!(plus.keywords(pinger).contains(Keywords::CANT_BE_BLOCKED));
    act(&mut plus, activation(pinger, 0));
    finish_payment(&mut plus);
    settle(&mut plus);
    assert_eq!(plus.state.players[p.other().index()].life, 19);
    assert_eq!(plus.object_view(pinger).zone, Zone::Hand);
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, draw, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    g.state.objects[rival as usize].tapped = true;
    act(&mut g, activation(niko, 1));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(pinger),
        },
    );
    choose_target(&mut g, Target::Card(rival));
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(niko, CounterKind::Loyalty), 2);
}

#[test]
fn koma_ignores_a_counter_then_both_upkeeps_make_serpents_for_its_two_sacrifice_modes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let koma = put(&mut g, p, "Koma, Cosmos Serpent", Zone::Hand);
    cast(&mut g, koma, None);
    act(&mut g, Action::Pass);
    let counter = put(&mut g, p.other(), "Cancel", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(koma)));
    settle(&mut g);
    assert!(g.on_battlefield(koma));
    assert_eq!(stats(&g, koma), (6, 6));
    for turn in [p, p.other()] {
        let mut branch = g.clone();
        branch.state.active = turn;
        branch.begin_step(Step::Upkeep);
        branch.prepare_triggers();
        settle(&mut branch);
        let coil = creature_tokens(&branch, p, 5335)[0].id;
        assert_eq!(stats(&branch, coil), (3, 3));
        assert!(branch.has_subtype(coil, "Serpent"));
    }
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    let coil = creature_tokens(&g, p, 5335)[0].id;
    let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bloodline Pretender", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    for mode in [0, 1] {
        let mut branch = g.clone();
        act(&mut branch, activation(koma, 0));
        act(&mut branch, Action::ChooseMode { mode });
        if mode == 0 {
            choose_target(&mut branch, Target::Card(land));
        }
        for id in [gear, foreign, koma] {
            let a = Action::ChooseAdditionalCost {
                object: branch.object_ref(id),
            };
            reject(&mut branch, a);
        }
        let a = Action::ChooseAdditionalCost {
            object: branch.object_ref(coil),
        };
        act(&mut branch, a);
        finish_payment(&mut branch);
        settle(&mut branch);
        assert!(creature_tokens(&branch, p, 5335).is_empty());
        if mode == 0 {
            assert!(branch.object_view(land).tapped);
            branch.untap_objects(&[land], untap_rules::UntapCause::Effect);
            reject(&mut branch, Action::TapMana { card: land });
        } else {
            assert!(branch.keywords(koma).contains(Keywords::INDESTRUCTIBLE));
            branch.finish_cleanup();
            assert!(!branch.keywords(koma).contains(Keywords::INDESTRUCTIBLE));
        }
    }
}
