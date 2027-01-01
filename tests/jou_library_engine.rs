//! Exact public library reveals, sampled amounts, destinations and name searches.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn empty_library(g: &mut Game, p: Player) {
    for &id in &g.state.players[p.index()].library.clone() {
        g.move_object(id, Zone::Exile);
    }
}

#[test]
fn revealed_mana_value_after_scry_drives_draw_damage_and_zero_without_moving_the_card() {
    const DRAW: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::scry(3),
                Instruction::RevealTopRememberManaValue,
                Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
        ..CardRules::EMPTY
    };
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Any),
            &[
                Instruction::scry(3),
                Instruction::RevealTopRememberManaValue,
                Instruction::damage_amount(AmountValue::MovedCount),
            ],
        ),
        ..CardRules::EMPTY
    };
    let draw = Card::from_name("Opt").unwrap();
    let damage = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(draw, &DRAW), (damage, &DAMAGE)]);
    let p = Player::P0;
    let q = p.other();
    for (spell, top, value) in [
        (draw, "Fire // Ice", 4),
        (draw, "Stonecoil Serpent", 0),
        (draw, "Island", 0),
        (damage, "Silver Scrutiny", 2),
    ] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, spell, Zone::Hand);
        let low = put(&mut g, p, "Forest", Zone::Library);
        let chosen = put(&mut g, p, top, Zone::Library);
        let high = put(&mut g, p, "Mountain", Zone::Library);
        cast(
            &mut g,
            source,
            (spell == damage).then_some(Target::Player(q)),
        );
        pass_pair(&mut g);
        assert!(g.observe(q).last_library_reveal.is_none());
        assert!(g.observe(q).zone_reveals.is_empty());
        for (card, destination) in [
            (chosen, LibraryDestination::Top),
            (high, LibraryDestination::Bottom),
            (low, LibraryDestination::Bottom),
        ] {
            act(&mut g, Action::ArrangeLibrary { card, destination });
        }
        let expected = Card::from_name(top).unwrap();
        let view = g.observe(q);
        assert_eq!(view.last_library_reveal.unwrap().revealed.card, expected);
        assert!(
            view.zone_reveals
                .iter()
                .any(|r| r.card == expected && r.from == Zone::Library)
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if spell == draw { value } else { 0 }
        );
        assert_eq!(
            g.state.players[1].life,
            if spell == damage {
                20 - i128::from(value)
            } else {
                20
            }
        );
        if spell == draw && value > 0 {
            assert!(view.known_hand.contains(&g.object_ref(chosen)));
            assert_eq!(g.object_view(chosen).zone, Zone::Hand);
        } else {
            assert_eq!(view.known_library_top[0].unwrap().card, expected);
            assert_eq!(g.object_view(chosen).zone, Zone::Library);
        }
    }
    let mut g = scenario(p);
    empty_library(&mut g, p);
    let source = spawn(&mut g, p, draw, Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert!(g.outcome().is_none());
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
}

#[test]
fn in_place_reveal_supplies_the_source_boost_only_to_the_original_incarnation() {
    const BOOST: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[
                Instruction::scry(1),
                Instruction::RevealTopRememberManaValue,
                Instruction::Grow {
                    subject: Subject::Source,
                    amount: AmountValue::MovedCount,
                    power: 1,
                    toughness: 0,
                },
            ],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BOOST)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let chosen = put(&mut g, p, "Divination", Zone::Library);
    let top = put(&mut g, p, "Forest", Zone::Library);
    act(
        &mut g,
        Action::Activate {
            card: source,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    for blink in [false, true] {
        let mut trial = g.clone();
        if blink {
            trial.move_object(source, Zone::Exile);
            trial.move_object(source, Zone::Battlefield);
        }
        pass_pair(&mut trial);
        act(
            &mut trial,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        assert_eq!(trial.stats(source).power, if blink { 2 } else { 5 });
        assert_eq!(trial.stats(source).toughness, 3);
        assert_eq!(trial.state.players[0].library.last(), Some(&chosen));
        assert_eq!(
            trial.observe(p.other()).known_library_top[0].unwrap().card,
            trial.object_view(chosen).card
        );
    }
}

const BOTH_TOPS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RevealEachLibraryTop,
            Instruction::may(2),
            Instruction::PutRememberedLibraryCardsIntoGraveyards,
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn both_tops_are_public_before_one_choice_between_a_batch_and_normal_draws() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &BOTH_TOPS)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(q);
        let source = spawn(&mut g, p, spell, Zone::Hand);
        let mine = put(&mut g, p, "Island", Zone::Library);
        let theirs = put(&mut g, q, "Mountain", Zone::Library);
        act(&mut g, Action::Pass);
        cast(&mut g, source, None);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(p));
        for viewer in [p, q] {
            let v = g.observe(viewer);
            assert_eq!(v.known_library_top[p.index()].unwrap().card, Card::Island);
            assert_eq!(v.known_library_top[q.index()].unwrap().card, Card::Mountain);
            assert_eq!(
                v.zone_reveals.iter().map(|r| r.owner).collect::<Vec<_>>(),
                [q, p]
            );
        }
        let checkpoint = g.snapshot();
        for accept in [true, false] {
            let choice = Action::ChooseOptional { accept };
            let index = g.legal_actions().iter().position(|a| *a == choice).unwrap();
            let mut indexed = g.clone();
            indexed.apply_index(p, g.revision(), index).unwrap();
            act(&mut g, choice);
            assert_eq!(g.snapshot(), indexed.snapshot());
            for (card, owner) in [(mine, p), (theirs, q)] {
                assert_eq!(
                    g.object_view(card).zone,
                    if accept { Zone::Graveyard } else { Zone::Hand }
                );
                assert_eq!(
                    g.state.players[owner.index()].cards_drawn_this_turn,
                    u64::from(!accept)
                );
                if !accept {
                    assert!(
                        g.observe(owner.other())
                            .known_hand
                            .contains(&g.object_ref(card))
                    );
                }
            }
            g.restore(&checkpoint).unwrap();
        }
    }
}

#[test]
fn empty_top_is_skipped_until_an_actual_draw_and_replacements_apply_only_to_draws() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &BOTH_TOPS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, spell, Zone::Hand);
    empty_library(&mut g, p.other());
    let card = put(&mut g, p, "Island", Zone::Library);
    let provider = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.replace_next_draw_with_top_exile_play(p, g.object_ref(provider));
    cast(&mut g, source, None);
    pass_pair(&mut g);
    assert!(g.observe(p).known_library_top[1].is_none());
    let mut move_top = g.clone();
    act(&mut move_top, Action::ChooseOptional { accept: true });
    assert!(move_top.outcome().is_none());
    assert_eq!(move_top.object_view(card).zone, Zone::Graveyard);
    act(&mut g, Action::ChooseOptional { accept: false });
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.outcome(), Some(Outcome::Winner(p)));
}

#[test]
fn library_depth_uses_current_subtypes_and_the_targets_owner_and_clamps_at_bottom() {
    const DEPTH: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
        subtype: Some("Plains"),
        ..CountFilter::controlled(LAND_KIND)
    }));
    const TUCK: CardRules = CardRules {
        effect: Effect::Creature(5, 6),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::PutTargetsBeneathTop(DEPTH)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &TUCK)]);
    let p = Player::P0;
    let q = p.other();
    for (depth, length) in [(0usize, 2usize), (1, 3), (2, 2), (3, 1), (2, 0)] {
        let mut g = scenario(p);
        empty_library(&mut g, q);
        for _ in 0..length {
            put(&mut g, q, "Island", Zone::Library);
        }
        let target = put(&mut g, q, "Bear Cub", Zone::Battlefield);
        let original = g.object_ref(target);
        g.change_controller(original, p);
        let source = spawn(&mut g, p, Card::HillGiant, Zone::Hand);
        cast(&mut g, source, None);
        pass_pair(&mut g);
        reject(&mut g, Action::FinishTargets);
        assert!(g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(source)
        }));
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        for i in 0..depth {
            put(
                &mut g,
                p,
                if i == 0 { "Prairie Stream" } else { "Plains" },
                Zone::Battlefield,
            );
        }
        put(&mut g, q, "Plains", Zone::Battlefield);
        let mut stale = g.clone();
        stale.move_object(target, Zone::Exile);
        stale.move_object(target, Zone::Battlefield);
        settle(&mut stale);
        assert!(stale.on_battlefield(target));
        assert!(stale.observe(q).last_target_library_move.is_none());
        settle(&mut g);
        let library = &g.state.players[q.index()].library;
        assert_eq!(library.len(), length + 1);
        assert_eq!(library[length.saturating_sub(depth)], target);
        for viewer in [p, q] {
            let view = g.observe(viewer);
            let movement = view.last_target_library_move.unwrap();
            assert_eq!(movement.owner, q);
            assert_eq!(movement.target_before, original);
            assert_eq!(
                movement.destination,
                if depth == 0 {
                    LibraryDestination::Top
                } else {
                    LibraryDestination::NthFromTop(u32::try_from(depth + 1).unwrap())
                }
            );
            if depth == 0 || length == 0 {
                assert_eq!(
                    view.known_library_top[q.index()].unwrap().card,
                    g.object_view(target).card
                );
            } else {
                assert!(view.known_library_top[q.index()].is_none());
            }
        }
    }
}

#[test]
fn dynamic_library_destination_and_wire_format_cover_more_than_sixteen_bits() {
    const DEEP: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[Instruction::PutTargetsBeneathTop(AmountValue::Fixed(
                u16::MAX,
            ))],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &DEEP)]);
    let mut g = scenario(Player::P0);
    let target = put(&mut g, Player::P1, "Bear Cub", Zone::Battlefield);
    let source = spawn(&mut g, Player::P0, spell, Zone::Hand);
    cast(&mut g, source, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(g.state.players[1].library[0], target);
    let destination = g
        .observe(Player::P0)
        .last_target_library_move
        .unwrap()
        .destination;
    assert_eq!(destination, LibraryDestination::NthFromTop(65536));
    let value = serde_json::to_value(destination).unwrap();
    assert_eq!(
        serde_json::from_value::<LibraryDestination>(value).unwrap(),
        destination
    );
}

const SUBTYPE_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ENCHANTMENT),
        &[Instruction::ExileTargetAndSearchControllerIfExiledSubtype(
            "God",
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exiled_subtype_and_name_search_the_former_controllers_zones_for_any_number() {
    let spell = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SUBTYPE_SEARCH)]);
    let god = "Heliod, Sun-Crowned";
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let target = put(&mut g, p, god, Zone::Battlefield);
        g.change_controller(g.object_ref(target), q);
        // Low devotion removes the creature subtype on the battlefield.
        assert!(!g.has_subtype(target, "God"));
        if p == Player::P1 {
            g.set_copy_recipe(
                g.object_ref(target),
                CopyRecipe::new(Card::from_name("Omen of the Sea").unwrap()),
            );
        }
        let mine = put(&mut g, p, god, Zone::Hand);
        let other_name = put(&mut g, q, "Omen of the Sea", Zone::Hand);
        let hand = put(&mut g, q, god, Zone::Hand);
        let library = put(&mut g, q, god, Zone::Library);
        let grave = put(&mut g, q, god, Zone::Graveyard);
        let left = put(&mut g, q, god, Zone::Graveyard);
        let source = spawn(&mut g, p, spell, Zone::Hand);
        cast(&mut g, source, Some(Target::Card(target)));
        pass_pair(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
        assert!(g.has_subtype(target, "God"));
        assert_eq!(g.actor(), Some(p));
        assert!(g.observe(p).effect_choice.is_some());
        assert!(g.observe(q).effect_choice.is_none());
        for id in [mine, other_name] {
            let object = g.object_ref(id);
            reject(&mut g, Action::SelectResolutionExile { object });
        }
        let start = g.snapshot();
        let seed = g.state.rng.0;
        act(&mut g, Action::FinishSearch);
        assert_ne!(g.state.rng.0, seed);
        assert_eq!(g.object_view(library).zone, Zone::Library);
        assert_eq!(g.object_view(grave).zone, Zone::Graveyard);
        g.restore(&start).unwrap();
        for id in [hand, library, grave] {
            let object = g.object_ref(id);
            act(&mut g, Action::SelectResolutionExile { object });
            assert!(g.observe(q).effect_choice.is_none());
        }
        let mut indexed = g.clone();
        let index = g
            .legal_actions()
            .iter()
            .position(|a| *a == Action::FinishSearch)
            .unwrap();
        indexed.apply_index(p, g.revision(), index).unwrap();
        act(&mut g, Action::FinishSearch);
        assert_eq!(indexed.snapshot(), g.snapshot());
        assert_ne!(g.state.rng.0, seed);
        assert_eq!(g.state.players[q.index()].cards_drawn_this_turn, 0);
        for id in [hand, library, grave] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(g.object_view(left).zone, Zone::Graveyard);
        assert_eq!(g.object_view(mine).zone, Zone::Hand);
        assert_eq!(g.object_view(other_name).zone, Zone::Hand);
    }
}

#[test]
fn no_subtype_search_for_a_copy_token_a_copied_subtype_or_a_prevented_exile() {
    let spell = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SUBTYPE_SEARCH)]);
    let god = Card::from_name("Heliod, Sun-Crowned").unwrap();
    let p = Player::P0;
    let q = p.other();
    for (token, prevented) in [(true, false), (false, false), (false, true)] {
        let mut g = scenario(p);
        let target = if token {
            g.stage_copy_creation(q, CopyRecipe::new(god), 1);
            g.state_based_actions();
            g.state
                .objects
                .iter()
                .position(|o| o.zone == Zone::Battlefield)
                .unwrap() as CardId
        } else if prevented {
            spawn(&mut g, q, god, Zone::Battlefield)
        } else {
            let enchantment = put(&mut g, q, "Omen of the Sea", Zone::Battlefield);
            g.set_copy_recipe(g.object_ref(enchantment), CopyRecipe::new(god));
            enchantment
        };
        let candidate = spawn(&mut g, q, god, Zone::Library);
        let source = spawn(&mut g, p, spell, Zone::Hand);
        cast(&mut g, source, Some(Target::Card(target)));
        let seed = g.state.rng.0;
        if prevented {
            with_prevented_zone_move(g.object_ref(target), || pass_pair(&mut g));
            assert!(g.on_battlefield(target));
        } else {
            pass_pair(&mut g);
            assert!(!g.on_battlefield(target));
        }
        assert!(g.observe(p).effect_choice.is_none());
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.rng.0, seed);
        assert_eq!(g.object_view(candidate).zone, Zone::Library);
    }
}
