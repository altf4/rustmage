use super::*;

#[test]
fn glittering_frost_makes_an_opponents_land_snow_and_gives_its_controller_the_extra_color() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let land = put(&mut g, q, "Forest", Zone::Battlefield);
    let aura = put(&mut g, p, "Glittering Frost", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(land)));
    settle(&mut g);
    assert!(g.object_view(land).snow && g.object_view(aura).snow);
    act(&mut g, Action::Pass);
    g.state.players[q.index()].mana = [0; 6];
    act(&mut g, Action::TapMana { card: land });
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    act(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 1, 0, 0],
        },
    );
    assert_eq!(g.state.players[q.index()].mana, [0, 0, 0, 1, 1, 0]);
    assert!(
        g.observe(q)
            .mana_lots
            .iter()
            .all(|lot| lot.snow_source && lot.player == q)
    );
    g.move_object(aura, Zone::Graveyard);
    assert!(!g.object_view(land).snow);
}

#[test]
fn greatness_compares_other_permanents_then_only_a_committed_cast_avoids_the_scry() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "In Search of Greatness", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let lion = put(&mut g, p, "Savannah Lions", Zone::Hand);
    let giant = put(&mut g, p, "Hill Giant", Zone::Hand);
    let top = put(&mut g, p, "Opt", Zone::Library);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let yes = Action::CastFreeDuringResolution {
        object: g.object_ref(lion),
        face: CastFace::Normal,
    };
    reach(&mut g, &yes);
    let no = Action::CastFreeDuringResolution {
        object: g.object_ref(giant),
        face: CastFace::Normal,
    };
    reject(&mut g, no);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(
        decline
            .observe(p)
            .library_choice
            .as_ref()
            .unwrap()
            .remaining[0]
            .id,
        top
    );
    scry(&mut decline, p, 1);
    act(&mut g, yes);
    if g.state.announcing.is_some() {
        pay(&mut g)
    }
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert!(g.on_battlefield(lion));
    assert_eq!(g.top_library_card(p), Some(top));
}

#[test]
fn counter_based_hand_cast_uses_the_exact_spell_face_and_last_known_counters() {
    use rustmage_core::cards::authored::CardRules;

    const RULES: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[])),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::Charge, 1),
                Instruction::CastHandFreeAtManaValue {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                    filter: CastFilter::InstantSorcery,
                },
            ],
        )],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Magistrate's Scepter").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RULES)]);

    for (p, counters, remove_source) in [(Player::P0, 1, false), (Player::P1, 2, true)] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, definition, Zone::Battlefield);
        game.add_counter(source, CounterKind::Charge, counters);
        let matching = put(&mut game, p, "Think Twice", Zone::Hand);
        put(&mut game, p, "Opt", Zone::Hand);
        put(&mut game, p, "Grizzly Bears", Zone::Hand);
        let top = put(&mut game, p, "Forest", Zone::Library);
        act(&mut game, activation(source, 0));
        pay(&mut game);
        if remove_source {
            let removal = put(&mut game, p.other(), "Disenchant", Zone::Hand);
            act(&mut game, Action::Pass);
            cast(&mut game, removal, Some(Target::Card(source)));
        }

        let cast = Action::CastFreeDuringResolution {
            object: game.object_ref(matching),
            face: CastFace::Normal,
        };
        reach(&mut game, &cast);
        let actions = game.legal_actions();
        let hand_casts: Vec<_> = actions
            .iter()
            .filter(|a| matches!(a, Action::CastFreeDuringResolution { .. }))
            .collect();
        assert_eq!(hand_casts, [&cast], "eligible spell faces");
        assert!(game.observe(p.other()).resolution_free_casts.is_none());
        if remove_source {
            assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        } else {
            assert_eq!(game.counter_count(source, CounterKind::Charge), 2);
        }

        let snapshot = game.snapshot();
        let index = actions.iter().position(|a| *a == cast).unwrap();
        let mut indexed = scenario(p.other());
        indexed.restore(&snapshot).unwrap();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, cast);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if game.state.announcing.is_some() {
            pay(&mut game);
        }
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(game.object_view(matching).zone, Zone::Graveyard);
    }
}

#[test]
fn horizon_seeker_boasts_once_after_attacking_and_reveals_the_basic() {
    let p = Player::P1;
    let mut g = scenario(p);
    let scout = put(&mut g, p, "Horizon Seeker", Zone::Battlefield);
    let land = put(&mut g, p, "Snow-Covered Forest", Zone::Library);
    let nonbasic = put(&mut g, p, "Temple Garden", Zone::Library);
    reject(&mut g, activation(scout, 0));
    reach(&mut g, &Action::Attack { card: scout });
    act(&mut g, Action::Attack { card: scout });
    act(&mut g, Action::FinishAttackers);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    act(&mut g, activation(scout, 0));
    pay(&mut g);
    let find = Action::ChooseSearch { card: land };
    reach(&mut g, &find);
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    let mut decline = g.clone();
    act(&mut decline, Action::FinishSearch);
    assert_eq!(decline.object_view(land).zone, Zone::Library);
    act(&mut g, find);
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(
        g.observe(p.other()).zone_reveals[0].card,
        g.object_view(land).card
    );
    g.state.players[p.index()].mana = [8; 6];
    reject(&mut g, activation(scout, 0));
}

#[test]
fn king_haralds_revenge_counts_only_the_casters_creatures_and_requires_one_block() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "King Harald's Revenge", Zone::Hand);
    let mut rival = g.clone();
    cast(&mut rival, spell, Some(Target::Card(giant)));
    settle(&mut rival);
    assert_eq!(stats(&rival, giant), (5, 5));
    assert!(rival.keywords(giant).contains(Keywords::TRAMPLE));
    cast(&mut g, spell, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
    reach(&mut g, &Action::Attack { card: bear });
    act(&mut g, Action::Attack { card: bear });
    act(&mut g, Action::FinishAttackers);
    let block = Action::Block {
        blocker: giant,
        attacker: bear,
    };
    reach(&mut g, &block);
    reject(&mut g, Action::FinishBlockers);
    act(&mut g, block);
    act(&mut g, Action::FinishBlockers);
    g.finish_cleanup();
    assert_eq!(stats(&g, bear), (2, 2));
    assert!(!g.keywords(bear).contains(Keywords::TRAMPLE));
}

#[test]
fn littjara_glade_warden_pays_an_owned_creature_card_to_grow_either_players_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let warden = put(&mut g, p, "Littjara Glade-Warden", Zone::Battlefield);
    assert!(g.has_subtype(warden, "God"));
    let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let theirs = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    reject(&mut g, activation(warden, 0));
    let fuel = put(&mut g, p, "Llanowar Elves", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 2];
    act(&mut g, activation(warden, 0));
    choose_target(&mut g, Target::Card(target));
    for id in [land, theirs] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(fuel);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(fuel).zone, Zone::Exile);
    assert!(g.object_view(warden).tapped);
    settle(&mut g);
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 2);
}

#[test]
fn masked_vandal_targets_only_an_opposing_artifact_or_enchantment_before_its_optional_cost() {
    let p = Player::P1;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Trickster's Talisman", Zone::Battlefield);
    let gear = put(&mut g, p.other(), "Trickster's Talisman", Zone::Battlefield);
    let enchant = put(&mut g, p.other(), "Phyrexian Arena", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let food = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let vandal = enter(&mut g, p, "Masked Vandal");
    assert!(g.has_subtype(vandal, "Elf"));
    for id in [own, rival] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        )
    }
    for id in [gear, enchant] {
        let mut branch = g.clone();
        choose_target(&mut branch, Target::Card(id));
        let select = Action::Sacrifice {
            object: branch.object_ref(food),
        };
        reach(&mut branch, &select);
        let mut decline = branch.clone();
        choose(&mut decline, |a| {
            matches!(
                a,
                Action::DeclineEffectPayment
                    | Action::FinishEffectChoice
                    | Action::ChooseOptional { accept: false }
            )
        });
        settle(&mut decline);
        assert!(decline.on_battlefield(id));
        assert_eq!(decline.object_view(food).zone, Zone::Graveyard);
        act(&mut branch, select);
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Exile);
        assert_eq!(branch.object_view(food).zone, Zone::Exile);
    }
}

#[test]
fn realmwalker_exposes_its_controllers_top_card_and_casts_only_creatures_of_the_chosen_type() {
    let p = Player::P1;
    let mut g = scenario(p);
    let other = put(&mut g, p, "Hill Giant", Zone::Library);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let provider = enter(&mut g, p, "Realmwalker");
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    settle(&mut g);
    assert!(g.has_subtype(provider, "Warrior"));
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().object,
        g.object_ref(bear)
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut g, bear, None);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    g.state.players[p.index()].mana = [8; 6];
    reject(&mut g, Action::AnnounceCast { card: other });
}

#[test]
fn rootless_yew_finds_either_six_power_or_six_toughness_and_allows_failing_the_search() {
    let p = Player::P1;
    let mut g = scenario(p);
    let tree = put(&mut g, p, "Rootless Yew", Zone::Battlefield);
    let power = put(&mut g, p, "Shakedown Heavy", Zone::Library);
    let toughness = put(&mut g, p, "Shivan Dragon", Zone::Library);
    let six = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let large_toughness = put(&mut g, p, "Rune-Sealed Wall", Zone::Library);
    g.move_object(tree, Zone::Graveyard);
    g.prepare_triggers();
    let pick = Action::ChooseSearch { card: power };
    reach(&mut g, &pick);
    for id in [toughness, six] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    let mut none = g.clone();
    act(&mut none, Action::FinishSearch);
    assert!(none.observe(p.other()).zone_reveals.is_empty());
    for id in [power, large_toughness] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseSearch { card: id });
        act(&mut branch, Action::FinishSearch);
        assert_eq!(branch.object_view(id).zone, Zone::Hand);
        assert_eq!(
            branch.observe(p.other()).zone_reveals[0].card,
            branch.object_view(id).card
        );
    }
}

#[test]
fn roots_of_wisdom_recovers_from_the_entire_graveyard_or_draws_only_if_nothing_matches() {
    let p = Player::P0;
    for can_return in [true, false] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Roots of Wisdom", Zone::Hand);
        let next = put(&mut g, p, "Opt", Zone::Library);
        let old = if can_return {
            Some(put(&mut g, p, "Llanowar Elves", Zone::Graveyard))
        } else {
            None
        };
        for name in ["Hill Giant", "Opt", "Grizzly Bears"] {
            put(&mut g, p, name, Zone::Library);
        }
        cast(&mut g, spell, None);
        passes(&mut g);
        if let Some(elf) = old {
            reject(&mut g, Action::FinishGraveyardReturn);
            let object = g.object_ref(elf);
            act(&mut g, Action::SelectGraveyardReturn { object });
            assert_eq!(g.object_view(elf).zone, Zone::Hand);
            assert_eq!(g.top_library_card(p), Some(next));
        } else {
            assert_eq!(g.object_view(next).zone, Zone::Hand);
        }
    }
}

#[test]
fn rune_of_might_draws_and_the_equipment_bonus_moves_to_the_current_bearer() {
    let p = Player::P1;
    let mut g = scenario(p);
    let one = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let two = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let gear = put(&mut g, p, "Trickster's Talisman", Zone::Battlefield);
    let rune = put(&mut g, p, "Rune of Might", Zone::Hand);
    let draw = g.state.players[p.index()].cards_drawn_this_turn;
    let mut direct = g.clone();
    cast(&mut direct, rune, Some(Target::Card(one)));
    settle(&mut direct);
    assert_eq!(stats(&direct, one), (3, 3));
    assert!(direct.keywords(one).contains(Keywords::TRAMPLE));
    assert_eq!(
        direct.state.players[p.index()].cards_drawn_this_turn,
        draw + 1
    );
    cast(&mut g, rune, Some(Target::Card(gear)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draw + 1);
    for (next, other) in [(one, two), (two, one)] {
        act(&mut g, activation(gear, 0));
        choose_target(&mut g, Target::Card(next));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(stats(&g, next), (4, 4));
        assert!(g.keywords(next).contains(Keywords::TRAMPLE));
        assert_eq!(stats(&g, other), (2, 2));
        assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn struggle_for_skemfar_puts_the_counter_only_on_its_first_target_then_fights_if_possible() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Struggle for Skemfar", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    let mut only = g.clone();
    act(&mut only, Action::FinishTargets);
    pay(&mut only);
    settle(&mut only);
    assert_eq!(stats(&only, bear), (3, 3));
    assert_eq!(only.object_view(rival).damage, 0);
    choose_target(&mut g, Target::Card(rival));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(rival).zone, Zone::Graveyard);
}
