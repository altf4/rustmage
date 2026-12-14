use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RED: Mana = [0, 0, 0, 1, 0, 0];

const SNOOP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RevealLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTop(
                CastFilter::Subtype("Goblin"),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::InheritLibraryTopActivations(
                "Goblin",
            )],
        },
    ],
    ..CardRules::EMPTY
};

const ACTIVATE: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
};

const DONOR: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(RED))],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: RED,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
            ..ACTIVATE
        },
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};

fn assert_face_only(game: &Game, viewer: Player, owner: Player, card: CardId) {
    let seen = game.observe(viewer).known_library_top[owner.index()].unwrap();
    assert_eq!(seen.object, RevealedLibraryCard::FACE_ONLY);
    assert_eq!(seen.card, game.object_view(card).card);
}

fn inherited(game: &Game, source: CardId, ability: u16) -> InheritedAbilityView {
    game.observe(Player::P0)
        .inherited_abilities
        .into_iter()
        .find(|entry| entry.source.card == source && entry.ability == ability)
        .unwrap()
}

fn announce_ability(entry: InheritedAbilityView) -> Action {
    Action::AnnounceInheritedAbility {
        source: entry.source,
        slot: entry.slot,
        counter_payment: Counters::default(),
    }
}

#[test]
fn revealed_kindred_top_supplies_activated_abilities_to_the_exact_recipient() {
    let player = Player::P0;
    let goblin = Card::from_name("Boggart Mischief").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (goblin, &DONOR)]);
    let mut game = scenario(player);
    let top = spawn(&mut game, player, goblin, Zone::Library);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let other_source = spawn(
        &mut game,
        player.other(),
        Card::GoblinPiker,
        Zone::Battlefield,
    );
    game.state.players[player.index()].mana = [0; 6];
    for viewer in [player, player.other()] {
        let seen = game.observe(viewer);
        if viewer == player {
            assert_eq!(
                seen.known_library_top[player.index()].unwrap().object,
                game.object_ref(top)
            );
        } else {
            assert_face_only(&game, viewer, player, top);
        }
        assert!(seen.known_library_top[player.other().index()].is_some());
        assert!(
            seen.inherited_abilities
                .iter()
                .all(|entry| entry.source.card != other_source)
        );
    }

    let mana = inherited(&game, source, 0);
    assert_eq!(mana.donor, game.object_ref(top));
    let private_donor = inherited(&game, source, 2);
    reject(&mut game, announce_ability(private_donor));
    act(
        &mut game,
        Action::AnnounceInheritedMana {
            source: mana.source,
            slot: mana.slot,
            counter_payment: Counters::default(),
            production: RED,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(source).tapped);
    assert!(!game.object_view(top).tapped);
    assert_eq!(game.state.players[player.index()].mana, RED);

    let action = announce_ability(inherited(&game, source, 1));
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    game.move_object(top, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(top, CounterKind::PlusOne), 0);
    assert!(game.observe(player).inherited_abilities.is_empty());
}

#[test]
fn casting_the_top_uses_neither_the_departing_nor_the_deferred_replacement_donor() {
    let player = Player::P0;
    let below = Card::from_name("Boggart Mischief").unwrap();
    let top = Card::from_name("Fanatical Firebrand").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (below, &DONOR), (top, &DONOR)]);
    let mut game = scenario(player);
    let replacement = spawn(&mut game, player, below, Zone::Library);
    let cast_top = spawn(&mut game, player, top, Zone::Library);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    let announce = Action::AnnounceCast { card: cast_top };
    reject(&mut game, announce.clone());

    game.state.players[player.index()].mana = RED;
    act(&mut game, announce);
    for viewer in [player, player.other()] {
        let seen = game.observe(viewer);
        assert!(seen.known_library_top[player.index()].is_none());
        assert!(seen.inherited_abilities.is_empty());
    }
    assert!(!game.legal_actions().iter().any(|action| {
        matches!(
            action,
            Action::AnnounceInheritedMana { .. } | Action::ActivateInheritedMana { .. }
        )
    }));
    pay(&mut game);
    assert_eq!(inherited(&game, source, 0).donor.card, replacement);
    assert_face_only(&game, player.other(), player, replacement);
}

#[test]
fn unrevealed_library_card_gets_a_new_identity_when_it_becomes_top_again() {
    let player = Player::P0;
    let donor = Card::from_name("Boggart Mischief").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (donor, &DONOR)]);
    let mut game = scenario(player);
    let top = spawn(&mut game, player, donor, Zone::Library);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    act(&mut game, Action::Pass);
    let prior = inherited(&game, source, 0);
    let cover = spawn(&mut game, player, Card::Forest, Zone::Hand);
    game.move_object(cover, Zone::Library);
    act(&mut game, Action::Pass);
    assert!(game.observe(player).inherited_abilities.is_empty());
    game.move_object(cover, Zone::Hand);
    let returned = inherited(&game, source, 0);
    assert_eq!(returned.donor.card, top);
    assert_ne!(returned.donor, prior.donor);
    assert_ne!(returned.slot, prior.slot);
}

const DRAW_TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 2)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn continuous_reveal_exposes_each_top_during_a_resolving_draw() {
    let player = Player::P0;
    let draw = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (draw, &DRAW_TWO)]);
    let mut game = scenario(player);
    let below = spawn(&mut game, player, Card::Forest, Zone::Library);
    let top = spawn(&mut game, player, Card::Forest, Zone::Library);
    let spell = spawn(&mut game, player, draw, Zone::Hand);
    spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    cast(&mut game, spell, None);
    settle(&mut game);
    let seen = game.observe(player.other());
    for card in [top, below] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(seen.known_hand.contains(&game.object_ref(card)));
    }
}

const TOP_OR_BOTTOM: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::OwnerLibrary]),
    ..CardRules::EMPTY
};

#[test]
fn below_top_placement_preserves_the_exact_used_exhaust_ability() {
    let player = Player::P0;
    let donor = Card::from_name("Greasewrench Goblin").unwrap();
    let chooser = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (chooser, &TOP_OR_BOTTOM)]);
    let mut game = scenario(player);
    let top = spawn(&mut game, player, donor, Zone::Library);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let bottom = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let bury = put(&mut game, player, "Bury in Books", Zone::Hand);
    let bottom_spell = spawn(&mut game, player, chooser, Zone::Hand);

    let exhaust = announce_ability(inherited(&game, source, 0));
    act(&mut game, exhaust.clone());
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    let used = inherited(&game, source, 0);
    assert!(used.used);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);

    cast(&mut game, bury, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(inherited(&game, source, 0), used);
    assert_eq!(game.object_ref(top), used.donor);
    let library = &game.state.players[player.index()].library;
    assert_eq!(&library[library.len() - 2..], &[second, top]);
    reject(&mut game, exhaust.clone());

    cast(&mut game, bottom_spell, Some(Target::Card(bottom)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let move_to_bottom = Action::ChooseLibraryDestination {
        object: game.object_ref(bottom),
        destination: LibraryDestination::Bottom,
    };
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == move_to_bottom)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, move_to_bottom.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, move_to_bottom);
    assert_eq!(game.snapshot(), indexed.snapshot());

    assert_eq!(game.state.players[player.index()].library[0], bottom);
    assert_eq!(inherited(&game, source, 0), used);
    assert_face_only(&game, player.other(), player, used.donor.card);
    reject(&mut game, exhaust);
}

const SHUFFLE_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ShuffleGraveyardIntoLibrary],
    ),
    ..CardRules::EMPTY
};

#[test]
fn losing_the_only_revealer_keeps_both_players_knowledge_until_hidden_reordering() {
    let player = Player::P0;
    let draw = Card::from_name("Opt").unwrap();
    let shuffle = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &SNOOP),
        (draw, &DRAW_TWO),
        (shuffle, &SHUFFLE_GRAVEYARD),
    ]);
    let mut game = scenario(player);
    let below = spawn(&mut game, player, Card::Island, Zone::Library);
    let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let remove = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let draw = spawn(&mut game, player, draw, Zone::Hand);
    let shuffle = spawn(&mut game, player, shuffle, Zone::Hand);
    let prior = inherited(&game, snoop, 0).donor;

    cast(&mut game, remove, Some(Target::Card(snoop)));
    settle(&mut game);
    assert_eq!(game.object_view(snoop).zone, Zone::Graveyard);
    let rollover = game.object_ref(top);
    assert_ne!(rollover, prior);
    assert!(game.observe(player).inherited_abilities.is_empty());
    assert_eq!(
        game.observe(player).known_library_top[player.index()]
            .unwrap()
            .object,
        rollover
    );
    assert_face_only(&game, player.other(), player, top);

    let mut shuffled = game.clone();
    cast(&mut shuffled, shuffle, None);
    settle(&mut shuffled);
    assert!(shuffled.observe(player.other()).known_library_top[player.index()].is_none());

    cast(&mut game, draw, None);
    settle(&mut game);
    let observation = game.observe(player.other());
    assert!(observation.known_hand.contains(&game.object_ref(top)));
    assert!(!observation.known_hand.contains(&game.object_ref(below)));
}

#[test]
fn blinking_a_revealer_rolls_the_donor_only_when_all_public_reveal_stops() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP)]);
    for has_second_provider in [false, true] {
        let mut game = scenario(player);
        let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
        let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
        if has_second_provider {
            spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
        }
        let prior = inherited(&game, snoop, 0);
        let blink = put(&mut game, player, "Planar Incision", Zone::Hand);
        cast(&mut game, blink, Some(Target::Card(snoop)));
        settle(&mut game);

        let current = inherited(&game, snoop, 0);
        assert_ne!(current.source, prior.source);
        assert_eq!(current.donor.card, top);
        assert_eq!(current.donor, game.object_ref(top));
        assert_eq!(current.donor == prior.donor, has_second_provider);
        assert_face_only(&game, player.other(), player, top);
    }
}

#[test]
fn keeping_a_revealed_scry_card_preserves_exhaust_until_that_card_is_bottomed() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP)]);
    let mut game = scenario(player);
    let below = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let source = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let temple = put(&mut game, player, "Temple of Epiphany", Zone::Hand);

    let exhaust = announce_ability(inherited(&game, source, 0));
    act(&mut game, exhaust.clone());
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    let used = inherited(&game, source, 0);
    assert!(used.used);

    act(&mut game, Action::PlayLand { card: temple });
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::EffectLibrary { player });

    let keep = Action::ArrangeLibrary {
        card: top,
        destination: LibraryDestination::Top,
    };
    let mut kept = game.clone();
    let index = kept
        .legal_actions()
        .iter()
        .position(|action| *action == keep)
        .unwrap();
    kept.apply_index(player, kept.revision(), index).unwrap();
    let mut raw = game.clone();
    act(&mut raw, keep);
    assert_eq!(raw.snapshot(), kept.snapshot());
    assert_eq!(inherited(&kept, source, 0), used);
    assert_eq!(kept.object_ref(top), used.donor);
    reject(&mut kept, exhaust);
    assert_face_only(&kept, player.other(), player, used.donor.card);

    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    let next = inherited(&game, source, 0);
    assert_eq!(next.donor, game.object_ref(below));
    assert!(!next.used);
    assert_ne!(game.object_ref(top), used.donor);
}

const DRAW_ONE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_phased_out_revealer_resumes_revealing_after_it_phases_in() {
    let player = Player::P0;
    let opponent = player.other();
    let draw = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (draw, &DRAW_ONE)]);
    let mut game = scenario(player);
    let after_return_draw = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let after_phased_draw = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let slip = put(&mut game, player, "Slip Out the Back", Zone::Hand);
    let draw = spawn(&mut game, player, draw, Zone::Hand);
    let prior = inherited(&game, snoop, 0);

    cast(&mut game, slip, Some(Target::Card(snoop)));
    settle(&mut game);
    assert_eq!(game.object_view(snoop).zone, Zone::PhasedOut);
    assert_eq!(game.object_ref(snoop), prior.source);
    assert_ne!(game.object_ref(top), prior.donor);
    assert!(game.observe(opponent).inherited_abilities.is_empty());

    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.top_library_card(player), Some(after_phased_draw));
    assert!(game.observe(opponent).known_library_top[player.index()].is_none());

    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.object_view(snoop).zone, Zone::PhasedOut);
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, player);
    assert_eq!(game.state.step, Step::Upkeep);
    assert_eq!(game.object_view(snoop).zone, Zone::Battlefield);
    assert_eq!(game.object_ref(snoop), prior.source);
    assert_eq!(
        inherited(&game, snoop, 0).donor,
        game.object_ref(after_phased_draw)
    );
    assert_face_only(&game, opponent, player, after_phased_draw);

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.step, Step::Draw);
    let seen = game.observe(opponent);
    assert!(
        seen.known_hand
            .contains(&game.object_ref(after_phased_draw))
    );
    assert_face_only(&game, opponent, player, after_return_draw);
    assert_eq!(
        inherited(&game, snoop, 0).donor,
        game.object_ref(after_return_draw)
    );
}

#[test]
fn a_private_two_card_scry_conceals_either_order_of_a_previously_public_top() {
    let player = Player::P0;
    let opponent = player.other();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP)]);
    let mut game = scenario(player);
    let below = spawn(&mut game, player, Card::Island, Zone::Library);
    let prior_top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let remove = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let librarian = put(&mut game, player, "Automatic Librarian", Zone::Hand);

    cast(&mut game, remove, Some(Target::Card(snoop)));
    settle(&mut game);
    assert_face_only(&game, opponent, player, prior_top);
    game.remember_private_library_top(player, opponent, game.object_ref(prior_top));
    cast(&mut game, librarian, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::EffectLibrary { player });

    let checkpoint = game.snapshot();
    let mut public = None;
    for [first, second] in [[prior_top, below], [below, prior_top]] {
        game.restore(&checkpoint).unwrap();
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: first,
                destination: LibraryDestination::Top,
            },
        );
        let finish = Action::ArrangeLibrary {
            card: second,
            destination: LibraryDestination::Top,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == finish)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, finish);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.top_library_card(player), Some(first));
        assert_eq!(
            game.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            game.object_ref(first)
        );
        let spectator = game.observe(opponent);
        assert!(spectator.known_library_top[player.index()].is_none());
        let mut observed = serde_json::to_value(spectator).unwrap();
        observed.as_object_mut().unwrap().remove("revision");
        if let Some(expected) = &public {
            assert_eq!(&observed, expected);
        } else {
            public = Some(observed);
        }
    }
}

#[test]
fn surveil_preserves_a_kept_donor_unless_a_replacement_shuffles() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP)]);
    for shuffle in [false, true] {
        let mut game = scenario(player);
        let below = if shuffle {
            put(&mut game, player, "Progenitus", Zone::Library)
        } else {
            spawn(&mut game, player, Card::Island, Zone::Library)
        };
        let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
        let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
        let maverick = put(&mut game, player, "Rubblebelt Maverick", Zone::Hand);

        let exhaust = announce_ability(inherited(&game, snoop, 0));
        act(&mut game, exhaust.clone());
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::DeclineEffectPayment);
        settle(&mut game);
        let used = inherited(&game, snoop, 0);
        assert!(used.used);

        cast(&mut game, maverick, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.pending, Pending::EffectLibrary { player });
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Top,
            },
        );
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: below,
                destination: LibraryDestination::Graveyard,
            },
        );
        assert_eq!(game.top_library_card(player), Some(top));
        let after = inherited(&game, snoop, 0);
        assert_eq!(after.donor, game.object_ref(top));
        if shuffle {
            assert_eq!(game.object_view(below).zone, Zone::Library);
            assert_ne!(after.donor, used.donor);
            assert!(!after.used);
        } else {
            assert_eq!(game.object_view(below).zone, Zone::Graveyard);
            assert_eq!(after, used);
            reject(&mut game, exhaust);
        }
    }
}

#[test]
fn public_surveil_departures_preserve_the_deducible_top_and_draw() {
    let player = Player::P0;
    let opponent = player.other();
    let draw = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (draw, &DRAW_ONE)]);
    for prevented in [false, true] {
        let mut game = scenario(player);
        let other = spawn(&mut game, player, Card::Island, Zone::Library);
        let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
        let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
        let remove = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let maverick = put(&mut game, player, "Rubblebelt Maverick", Zone::Hand);
        let draw = spawn(&mut game, player, draw, Zone::Hand);

        cast(&mut game, remove, Some(Target::Card(snoop)));
        settle(&mut game);
        assert_face_only(&game, opponent, player, top);

        cast(&mut game, maverick, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Top,
            },
        );
        let exact = game.object_ref(other);
        rustmage_core::engine::zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| {
            slot.set(prevented.then_some(exact));
            act(
                &mut game,
                Action::ArrangeLibrary {
                    card: other,
                    destination: LibraryDestination::Graveyard,
                },
            );
            slot.set(None);
        });
        assert_eq!(game.top_library_card(player), Some(top));
        assert_eq!(
            game.object_view(other).zone,
            if prevented {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            game.observe(opponent).known_library_top[player.index()].map(|top| top.object),
            (!prevented).then_some(RevealedLibraryCard::FACE_ONLY)
        );
        cast(&mut game, draw, None);
        settle(&mut game);
        assert_eq!(
            game.observe(opponent)
                .known_hand
                .contains(&game.object_ref(top)),
            !prevented
        );
    }
}

#[test]
fn a_bottom_only_choice_shares_the_top_draw_with_its_actual_witnesses() {
    let player = Player::P0;
    let opponent = player.other();
    let draw = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(draw, &DRAW_ONE)]);
    for (uninspected, controlled) in [(false, false), (false, true), (true, true)] {
        let mut game = scenario(player);
        while let Some(card) = game.top_library_card(player) {
            game.move_object(card, Zone::Graveyard);
        }
        if uninspected {
            spawn(&mut game, player, Card::Forest, Zone::Library);
        }
        let first = spawn(&mut game, player, Card::Island, Zone::Library);
        let second = spawn(&mut game, player, Card::Mountain, Zone::Library);
        let librarian = put(&mut game, player, "Automatic Librarian", Zone::Hand);
        let spell = spawn(&mut game, player, draw, Zone::Hand);
        if controlled {
            game.schedule_player_control(player, opponent, false);
            game.begin_player_control_turn();
            assert_eq!(game.decision_controller(player), opponent);
        }

        cast(&mut game, librarian, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        for card in [first, second] {
            act(
                &mut game,
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        if controlled {
            game.begin_player_control_turn();
            assert_eq!(game.decision_controller(player), player);
        }
        for (viewer, witnessed) in [
            (player, !uninspected),
            (opponent, controlled && !uninspected),
        ] {
            let exact = game.object_ref(first);
            assert_eq!(
                game.visible_library_top(viewer, player),
                witnessed.then_some(exact)
            );
            assert_eq!(
                game.observe(viewer).known_library_top[player.index()]
                    .map(|top| (top.object, top.card)),
                witnessed.then_some((
                    if viewer == player {
                        exact
                    } else {
                        RevealedLibraryCard::FACE_ONLY
                    },
                    Card::Island
                ))
            );
        }

        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(
            game.observe(opponent)
                .known_hand
                .contains(&game.object_ref(first)),
            controlled && !uninspected
        );
    }
}

#[test]
fn a_no_match_transformation_shuffle_replaces_old_top_knowledge() {
    let player = Player::P0;
    let opponent = player.other();
    let draw = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP), (draw, &DRAW_ONE)]);
    for (singleton, continuous, witnessed_before) in [
        (false, false, true),
        (false, true, true),
        (true, false, true),
        (true, false, false),
        (true, true, true),
    ] {
        let mut game = scenario(player);
        if singleton {
            while let Some(card) = game.top_library_card(player) {
                game.move_object(card, Zone::Graveyard);
            }
        }
        let top = spawn(&mut game, player, Card::Island, Zone::Library);
        if witnessed_before {
            let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
            if !continuous {
                let remove = spawn(&mut game, player, Card::Shock, Zone::Hand);
                cast(&mut game, remove, Some(Target::Card(snoop)));
                settle(&mut game);
            }
        }
        let other = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let known = game.object_ref(top);
        assert_eq!(
            game.observe(opponent).known_library_top[player.index()].map(|top| top.object),
            witnessed_before.then_some(RevealedLibraryCard::FACE_ONLY)
        );
        if singleton {
            let mut generic = game.clone();
            generic.shuffle_library_cards(player);
            assert_eq!(
                generic.observe(opponent).known_library_top[player.index()].map(|top| top.object),
                witnessed_before.then_some(RevealedLibraryCard::FACE_ONLY)
            );
        }

        let spell = put(&mut game, player, "Chaotic Transformation", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        for _ in 0..6 {
            if !matches!(game.state.pending, Pending::Targets { .. }) {
                break;
            }
            let target = Action::ChooseTarget {
                target: Target::Card(other),
            };
            if game.legal_actions().contains(&target) {
                act(&mut game, target);
            }
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(other).zone, Zone::Exile);
        let seen = game.observe(opponent).known_library_top[player.index()].map(|top| top.object);
        let actual = game
            .top_library_card(player)
            .map(|top| game.object_ref(top));
        assert_eq!(
            seen,
            (continuous || singleton).then_some(RevealedLibraryCard::FACE_ONLY)
        );
        if singleton {
            assert_eq!(actual, Some(known));
            let draw = spawn(&mut game, player, draw, Zone::Hand);
            cast(&mut game, draw, None);
            settle(&mut game);
            assert!(
                game.observe(opponent)
                    .known_hand
                    .contains(&game.object_ref(top))
            );
        }
    }
}

#[test]
fn feldons_cane_keeps_a_singleton_donors_used_exhaust_when_its_graveyard_is_empty() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP)]);
    let mut game = scenario(player);
    while let Some(card) = game.top_library_card(player) {
        game.move_object(card, Zone::Exile);
    }
    let top = put(&mut game, player, "Greasewrench Goblin", Zone::Library);
    let snoop = spawn(&mut game, player, Card::GoblinPiker, Zone::Battlefield);
    let cane = put(&mut game, player, "Feldon's Cane", Zone::Battlefield);
    spawn(&mut game, player, Card::Island, Zone::Hand);

    let exhaust = announce_ability(inherited(&game, snoop, 0));
    act(&mut game, exhaust.clone());
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    let used = inherited(&game, snoop, 0);
    assert!(used.used);
    assert_eq!(used.donor, game.object_ref(top));
    assert!(
        !game
            .state
            .objects
            .iter()
            .any(|object| object.zone == Zone::Graveyard)
    );

    act(
        &mut game,
        Action::AnnounceActivate {
            card: cane,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(cane).zone, Zone::Exile);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);

    assert_eq!(game.state.players[player.index()].library.as_slice(), [top]);
    assert_eq!(inherited(&game, snoop, 0), used);
    assert_face_only(&game, player.other(), player, used.donor.card);
    reject(&mut game, exhaust);
}

#[test]
fn a_spectator_cannot_trace_duplicate_goblins_through_inherited_ability_slots() {
    let player = Player::P0;
    let opponent = player.other();
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SNOOP)]);
    let mut root = scenario(player);
    while let Some(card) = root.top_library_card(player) {
        root.move_object(card, Zone::Exile);
    }
    let lower = put(&mut root, player, "Greasewrench Goblin", Zone::Library);
    let top = put(&mut root, player, "Greasewrench Goblin", Zone::Library);
    let source = spawn(&mut root, player, Card::GoblinPiker, Zone::Battlefield);
    let exact = inherited(&root, source, 0);
    assert_eq!(exact.donor, root.object_ref(top));
    let spectator = root.observe(opponent).inherited_abilities;
    assert!(!spectator.is_empty());
    assert!(spectator.iter().all(|row| {
        row.source == root.object_ref(source)
            && row.donor == RevealedLibraryCard::FACE_ONLY
            && row.slot == 0
    }));

    let spell = put(&mut root, player, "See the Truth", Zone::Hand);
    cast(&mut root, spell, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    let mut public = None;
    for (chosen, remaining) in [(top, lower), (lower, top)] {
        let mut game = root.clone();
        act(&mut game, Action::SelectLibrary { card: chosen });
        act(&mut game, Action::FinishLibrarySelection);
        act(&mut game, Action::OrderLibraryBottom { card: remaining });
        settle(&mut game);
        let actual = inherited(&game, source, 0);
        assert_eq!(actual.donor, game.object_ref(remaining));
        assert!(game.legal_actions().contains(&announce_ability(actual)));

        let view = game.observe(opponent);
        assert!(
            view.inherited_abilities
                .iter()
                .all(|row| { row.donor == RevealedLibraryCard::FACE_ONLY && row.slot == 0 })
        );
        let observation = serde_json::to_value(view).unwrap();
        if let Some(other) = &public {
            assert_eq!(&observation, other);
        } else {
            public = Some(observation);
        }
    }
}
