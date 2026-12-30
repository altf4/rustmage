//! APNAP private discard choices and simultaneous public library events.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OPTIONAL_DISCARDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::MayDiscardOrLoseLife {
            players: PlayerSet::Each,
            amount: 3,
        }],
    ),
    ..CardRules::EMPTY
};
const SWAP_REVEALS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::PLAYER,
            min: 2,
            max: 2,
        }),
        &[Instruction::RevealTargetTopsToHandLoseOtherManaValue],
    ),
    ..CardRules::EMPTY
};
const PLAYER_HEXPROOF: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::PlayerHexproofThisTurn]),
    ..CardRules::EMPTY
};
const SIMULTANEOUS_LOSS_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            event: &TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            guard: StepGuard::Expression {
                value: StatValue::OpponentLifeAtMost(17),
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_discard(game: &mut Game, controller: Player) {
    let spell = put(game, controller, "Divination", Zone::Hand);
    cast(game, spell, None);
    resolve_top(game);
}

fn cast_reveal(game: &mut Game, controller: Player) {
    let spell = put(game, controller, "Divination", Zone::Hand);
    announce(
        game,
        spell,
        &[Target::Player(Player::P0), Target::Player(Player::P1)],
    );
}

#[test]
fn private_discards_compare_only_types_shared_by_actual_known_moves() {
    const COMPARE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::Discard {
                    players: PlayerSet::Each,
                    amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                    remember: Some(DiscardResult::SharedKinds),
                },
                Instruction::IfDiscardedKinds {
                    kinds: u16::MAX,
                    skip: 1,
                },
                Instruction::gain_life(1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &COMPARE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let first = put(&mut game, player, "Gingerbrute", Zone::Hand);
        let alternate = put(&mut game, player, "Island", Zone::Hand);
        let second = put(&mut game, opponent, "Rope", Zone::Hand);
        let third = put(&mut game, opponent, "Hill Giant", Zone::Hand);
        let mut missing = game.clone();
        missing.move_object(second, Zone::Exile);
        missing.move_object(third, Zone::Exile);
        cast_discard(&mut missing, player);
        act(&mut missing, Action::Discard { card: first });
        settle(&mut missing);
        assert_eq!(missing.state.players[player.index()].life, 20);

        put(&mut game, player, "Rest in Peace", Zone::Battlefield);
        cast_discard(&mut game, player);
        let saved = game.snapshot();
        act(&mut game, Action::Discard { card: first });
        assert_eq!(game.actor(), Some(opponent));
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert!(game.observe(opponent).effect_discards.is_empty());
        reject(&mut game, Action::Discard { card: alternate });
        let mut different = game.clone();
        different.restore(&saved).unwrap();
        act(&mut different, Action::Discard { card: alternate });
        let mut view = different.observe(opponent);
        view.revision = game.revision();
        assert_eq!(
            serde_json::to_value(view).unwrap(),
            serde_json::to_value(game.observe(opponent)).unwrap()
        );
        for (mut branch, choice, expected) in [
            (game.clone(), second, 21),
            (game, third, 21),
            (different, second, 20),
        ] {
            let action = Action::Discard { card: choice };
            let index = branch
                .legal_actions()
                .iter()
                .position(|a| a == &action)
                .unwrap();
            let mut indexed = branch.clone();
            act(&mut branch, action);
            indexed
                .apply_index(opponent, indexed.revision(), index)
                .unwrap();
            assert_eq!(branch.snapshot(), indexed.snapshot());
            settle(&mut branch);
            assert_eq!(branch.object_view(choice).zone, Zone::Exile);
            assert_eq!(branch.state.players[player.index()].life, expected);
        }
    }
}

#[test]
fn simultaneous_discards_keep_chosen_identities_private_until_both_players_finish() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &OPTIONAL_DISCARDS)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let first = put(&mut game, player, "Island", Zone::Hand);
        let alternate = put(&mut game, player, "Mountain", Zone::Hand);
        let second = put(&mut game, opponent, "Plains", Zone::Hand);
        cast_discard(&mut game, player);
        assert_eq!(game.actor(), Some(player));
        assert_eq!(
            game.observe(opponent).optional_effect_discards,
            Some([None; 2])
        );
        let choose_first = Action::Discard { card: first };
        let start = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choose_first)
            .unwrap();
        let mut indexed = game.clone();
        act(&mut game, choose_first);
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.actor(), Some(opponent));
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        let mut public = [None; 2];
        public[player.index()] = Some(true);
        let view = game.observe(opponent);
        assert_eq!(view.optional_effect_discards, Some(public));
        assert!(view.effect_discards.is_empty());
        assert_eq!(game.observe(player).effect_discards, [first]);
        assert!(
            view.objects
                .iter()
                .all(|object| object.id != first && object.id != alternate)
        );

        indexed.restore(&start).unwrap();
        act(&mut indexed, Action::Discard { card: alternate });
        let original = game.observe(opponent);
        let mut different_hidden_card = indexed.observe(opponent);
        different_hidden_card.revision = original.revision;
        assert_eq!(
            serde_json::to_value(original).unwrap(),
            serde_json::to_value(different_hidden_card).unwrap()
        );
        act(&mut game, Action::Discard { card: second });
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.state.players[opponent.index()].life, 20);

        act(&mut indexed, Action::ChooseOptional { accept: false });
        assert_eq!(indexed.object_view(alternate).zone, Zone::Graveyard);
        assert_eq!(indexed.object_view(second).zone, Zone::Hand);
        assert_eq!(indexed.state.players[player.index()].life, 20);
        assert_eq!(indexed.state.players[opponent.index()].life, 17);
    }
}

struct ClearPrevention;
impl Drop for ClearPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| target.set(None));
    }
}

#[test]
fn discard_fallback_uses_legal_payments_and_commits_both_life_losses_before_observers() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &OPTIONAL_DISCARDS),
        (card("Bear Cub"), &SIMULTANEOUS_LOSS_OBSERVER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let prevented = put(&mut game, player, "Forest", Zone::Hand);
    let redirected = put(&mut game, opponent, "Wilt-Leaf Liege", Zone::Hand);
    cast_discard(&mut game, player);
    act(&mut game, Action::Discard { card: prevented });
    {
        let _clear = ClearPrevention;
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| {
            target.set(Some(game.object_ref(prevented)));
        });
        act(&mut game, Action::Discard { card: redirected });
    }
    settle(&mut game);
    assert_eq!(game.object_view(prevented).zone, Zone::Hand);
    assert_eq!(game.object_view(redirected).zone, Zone::Battlefield);
    assert_eq!(
        game.state.players[player.index()].cards_discarded_this_turn,
        0
    );
    assert_eq!(
        game.state.players[opponent.index()].cards_discarded_this_turn,
        1
    );
    // The legal optional cost was paid even though its move was prevented.
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[opponent.index()].life, 20);

    let mut both = scenario(player);
    put(&mut both, player, "Bear Cub", Zone::Battlefield);
    put(&mut both, player, "Forest", Zone::Hand);
    cast_discard(&mut both, player);
    act(&mut both, Action::ChooseOptional { accept: false });
    assert_eq!(both.state.players[player.index()].life, 17);
    assert_eq!(both.state.players[opponent.index()].life, 17);
    settle(&mut both);
    assert_eq!(both.state.players[player.index()].life, 18);
    assert_eq!(both.state.players[opponent.index()].life, 17);
}

#[test]
fn both_public_tops_are_revealed_and_taken_without_drawing_even_after_one_target_fails() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &SWAP_REVEALS),
        (card("Opt"), &PLAYER_HEXPROOF),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    for partial in [false, true] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Dune Drifter", Zone::Library);
        let foreign = put(&mut game, opponent, "Shivan Dragon", Zone::Library);
        let old_own = game.object_ref(own);
        let old_foreign = game.object_ref(foreign);
        cast_reveal(&mut game, player);
        if partial {
            let response = put(&mut game, opponent, "Opt", Zone::Hand);
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(opponent));
            cast(&mut game, response, None);
        }
        settle(&mut game);
        assert_eq!(game.object_view(own).zone, Zone::Hand);
        assert_ne!(game.object_ref(own), old_own);
        let own_hand = game.object_ref(own);
        assert!(game.observe(opponent).known_hand.contains(&own_hand));
        assert_eq!(
            game.state.players[player.index()].life,
            if partial { 20 } else { 14 }
        );
        assert_eq!(
            game.state.players[opponent.index()].life,
            if partial { 20 } else { 18 }
        );
        let reveals = game.observe(player).zone_reveals;
        assert_eq!(reveals.len(), if partial { 1 } else { 2 });
        assert_eq!(reveals[0].card, card("Dune Drifter"));
        assert_eq!(reveals[0].owner, player);
        assert_eq!(reveals[0].from, Zone::Library);
        if partial {
            assert_eq!(game.object_ref(foreign), old_foreign);
            assert_eq!(game.object_view(foreign).zone, Zone::Library);
            assert!(game.observe(player).known_library_top[opponent.index()].is_none());
        } else {
            assert_eq!(reveals[1].card, card("Shivan Dragon"));
            assert_eq!(reveals[1].owner, opponent);
            assert_eq!(reveals[1].from, Zone::Library);
            assert_eq!(game.object_view(foreign).zone, Zone::Hand);
            assert!(
                game.observe(player)
                    .known_hand
                    .contains(&game.object_ref(foreign))
            );
        }
        for p in [player, opponent] {
            assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
        }
    }
}

#[test]
fn empty_library_does_not_draw_and_a_prevented_move_keeps_the_top_public() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SWAP_REVEALS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    for id in game.state.players[player.index()].library.clone() {
        game.move_object(id, Zone::Exile);
    }
    let foreign = put(&mut game, opponent, "Shivan Dragon", Zone::Library);
    let top = game.object_ref(foreign);
    cast_reveal(&mut game, player);
    let _clear = ClearPrevention;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| target.set(Some(top)));
    settle(&mut game);
    assert!(game.outcome().is_none());
    assert_eq!(game.state.players[player.index()].life, 14);
    assert_eq!(game.state.players[opponent.index()].life, 20);
    assert_eq!(game.object_ref(foreign), top);
    assert_eq!(game.object_view(foreign).zone, Zone::Library);
    assert_eq!(game.visible_library_top(player, opponent), Some(top));
    let seen = game.observe(player).known_library_top[opponent.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (
            RevealedLibraryCard::FACE_ONLY,
            game.object_view(foreign).card
        )
    );
    assert_eq!(
        game.observe(opponent).known_library_top[opponent.index()]
            .unwrap()
            .object,
        top
    );
}

const NONCREATURE_NONLAND_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnPermanentsWithoutKinds(1 | 2)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn untargeted_bounce_excludes_live_creatures_and_lands() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &NONCREATURE_NONLAND_RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact_creature = put(&mut game, player, "Solemn Simulacrum", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    let own_artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let artifact = put(
        &mut game,
        player.other(),
        "Swiftfoot Boots",
        Zone::Battlefield,
    );
    game.change_controller(game.object_ref(artifact), player);
    let enchantment = put(&mut game, player.other(), "Omniscience", Zone::Battlefield);
    cast_discard(&mut game, player);

    for id in [artifact_creature, land] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    for id in [own_artifact, artifact, enchantment] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(artifact).controller, player.other());
}

const DESTROY_DAMAGED_OTHERS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyOtherDamagedCreatures],
    }],
    ..CardRules::EMPTY
};

#[test]
fn damaged_group_excludes_the_source_prevented_damage_and_old_incarnations() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DESTROY_DAMAGED_OTHERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let actual = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let shielded = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blinked = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
    let indestructible = put(&mut game, player, "Darksteel Colossus", Zone::Battlefield);
    game.add_counter(shielded, CounterKind::Shield, 1);
    for target in [actual, shielded, blinked, indestructible] {
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
    }
    game.move_object(blinked, Zone::Exile);
    game.move_object(blinked, Zone::Battlefield);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, source, None);
    resolve_top(&mut game);
    let response = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, response, Some(Target::Card(source)));
    settle(&mut game);

    assert_eq!(game.object_view(actual).zone, Zone::Graveyard);
    for id in [shielded, blinked, indestructible, source] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

const RANDOM_DISCARD_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardRandomRememberKinds(PlayerSet::Controller, 1),
            Instruction::IfDiscardedKinds { kinds: 16, skip: 1 },
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn random_discard_uses_only_the_known_kind_of_an_actual_discard() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &RANDOM_DISCARD_DAMAGE)]);
    let player = Player::P0;
    for (hand, prevent, damage) in [
        (None, false, 0),
        (Some("Mountain"), false, 0),
        (Some("Short Bow"), true, 0),
        (Some("Short Bow"), false, 2),
    ] {
        let mut game = scenario(player);
        let discard = hand.map(|name| put(&mut game, player, name, Zone::Hand));
        let _clear = ClearPrevention;
        if prevent {
            let exact = game.object_ref(discard.unwrap());
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| target.set(Some(exact)));
        }
        cast_discard(&mut game, player);
        assert_eq!(game.state.players[player.other().index()].life, 20 - damage);
        if let Some(id) = discard {
            assert_eq!(
                game.object_view(id).zone,
                if prevent { Zone::Hand } else { Zone::Graveyard }
            );
        }
    }
}

#[test]
fn rejection_counter_is_an_owned_named_counter() {
    let mut game = scenario(Player::P0);
    let creature = put(&mut game, Player::P0, "Hill Giant", Zone::Battlefield);
    game.add_counter(creature, CounterKind::Rejection, 1);
    let original = game.snapshot();
    assert_eq!(game.counter_count(creature, CounterKind::Rejection), 1);
    let mut copy = game.clone();
    copy.add_counter(creature, CounterKind::Rejection, 2);
    assert_eq!(copy.counter_count(creature, CounterKind::Rejection), 3);
    assert_eq!(game.snapshot(), original);
    copy.restore(&original).unwrap();
    assert_eq!(copy.snapshot(), original);
}

const ELF_OR_ELEMENTAL: LibrarySelectionFilter = LibrarySelectionFilter::AnyOf(&[
    LibrarySelectionFilter::Subtype("Elf"),
    LibrarySelectionFilter::Subtype("Elemental"),
]);
const ORDINAL_LOOK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::gain_life(1),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: ELF_OR_ELEMENTAL,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilMatch(ELF_OR_ELEMENTAL),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_bounded_public_reveal_stops_at_the_first_match_on_the_second_resolution() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ORDINAL_LOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let beyond = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let stop = put(&mut game, player, "Elvish Archdruid", Zone::Library);
    let reveal = put(&mut game, player, "Island", Zone::Library);
    let lands = (0..3)
        .map(|_| put(&mut game, player, "Forest", Zone::Hand))
        .collect::<Vec<_>>();
    game.state.players[player.index()].extra_land_plays_granted = 2;
    game.state.players[player.index()].extra_land_plays_remaining = 2;
    act(&mut game, Action::PlayLand { card: lands[0] });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.object_view(stop).zone, Zone::Library);

    act(&mut game, Action::PlayLand { card: lands[1] });
    resolve_top(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    let view = game.observe(player.other()).library_selection.unwrap();
    assert_eq!(
        view.remaining
            .iter()
            .map(|object| object.id)
            .collect::<Vec<_>>(),
        [reveal, stop]
    );
    reject(&mut game, Action::SelectLibrary { card: beyond });
    act(&mut game, Action::SelectLibrary { card: stop });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(stop).zone, Zone::Hand);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&reveal)
    );

    act(&mut game, Action::PlayLand { card: lands[2] });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.object_view(beyond).zone, Zone::Library);
}

const DISTRIBUTE_DEATH_COUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::CreaturesDiedThisTurn)),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::PlusOne,
                    filter: BattlefieldFilter::YOUR_CREATURE,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::MovedCount,
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn scaled_distribution_uses_resolving_deaths_and_skips_with_no_recipients() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISTRIBUTE_DEATH_COUNT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let one = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let two = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let another = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    for target in [victim, another] {
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(target)));
        resolve_top(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    }
    let mut no_recipients = game.clone();
    no_recipients.move_object(one, Zone::Exile);
    no_recipients.move_object(two, Zone::Exile);
    settle(&mut no_recipients);
    assert_eq!(no_recipients.state.players[player.index()].life, 22);
    assert_eq!(no_recipients.state.pending, Pending::Priority);

    resolve_top(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    let decline = Action::ChooseOptional { accept: false };
    let mut no_counters = game.clone();
    act(&mut no_counters, decline.clone());
    settle(&mut no_counters);
    assert_eq!(no_counters.state.players[player.index()].life, 22);
    assert_eq!(no_counters.counter_count(one, CounterKind::PlusOne), 0);
    assert_eq!(no_counters.counter_count(two, CounterKind::PlusOne), 0);
    let first = Action::ChooseEffectObject {
        object: game.object_ref(one),
    };
    let second = Action::ChooseEffectObject {
        object: game.object_ref(two),
    };
    act(&mut game, first);
    reject(&mut game, decline);
    assert_eq!(game.counter_count(one, CounterKind::PlusOne), 0);
    act(&mut game, second);
    assert_eq!(game.counter_count(one, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(two, CounterKind::PlusOne), 1);
}

const LINKED_MAXIMUM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::in_your_graveyard(1),
            min: 0,
            max: 2,
        }),
        &[
            Instruction::ExileTargetsLinkedRememberGreatestManaValue,
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn linked_maximum_counts_only_the_cards_actually_exiled() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &LINKED_MAXIMUM)]);
    let player = Player::P0;
    for prevent in [false, true] {
        let mut game = scenario(player);
        let low = put(&mut game, player, "Ruby, Daring Tracker", Zone::Graveyard);
        let high = put(
            &mut game,
            player,
            "Ghalta, Stampede Tyrant",
            Zone::Graveyard,
        );
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        announce(&mut game, spell, &[Target::Card(low), Target::Card(high)]);
        let _clear = ClearPrevention;
        if prevent {
            let exact = game.object_ref(high);
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| target.set(Some(exact)));
        }
        settle(&mut game);
        let expected = if prevent { 2 } else { 8 };
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            expected
        );
        assert_eq!(
            game.state.players[player.index()].life,
            20 - i128::from(expected)
        );
        assert_eq!(game.object_view(low).zone, Zone::Exile);
        assert_eq!(
            game.object_view(high).zone,
            if prevent {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}
