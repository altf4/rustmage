//! Private looks, sampled deployment limits, live domain, and departure receipts.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const SOURCE: Card = Card::GrizzlyBears;
const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    ..CardRules::EMPTY
};
const fn attack_trigger(program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program,
    }
}

const FLAMESAGE: CardRules = CardRules {
    triggers: &[attack_trigger(&[
        Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 0,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(4 | 8),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Amount(AmountValue::SourcePower),
            destination: LibraryPickDestination::Exile,
            public: false,
            maximum_mana_value: Some(AmountValue::SourcePower),
        }),
        Instruction::CastRememberedExileFree,
    ])],
    ..ATTACKER
};
const GOBLIN: Card = Card::from_catalogue_id(5324);
const RULIK: CardRules = CardRules {
    triggers: &[attack_trigger(&[
        Instruction::SelectLibraryToRememberEntryCount {
            effect: LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 1,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(2),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Keep,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::BattlefieldTapped,
                public: false,
                maximum_mana_value: None,
            },
            kinds: 0,
        },
        Instruction::IfAmountAtLeast {
            value: AmountValue::MovedCount,
            minimum: 1,
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::CreateTokens {
            token: GOBLIN,
            amount: 1,
            tapped: false,
        },
    ])],
    ..ATTACKER
};
const JHOIRA: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Ingenuity,
                amount: 2,
            },
            Instruction::PutHandFilteredUpTo {
                filter: SearchFilter::Artifact,
                maximum: AmountValue::SourceCounterQuantity(CounterKind::Ingenuity),
            },
        ],
    }],
    ..CardRules::EMPTY
};
const BORTUK: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::IfTargetManaValueAtMostAmount {
                maximum: AmountValue::Stat(StatValue::ControllerDomain),
                skip: 2,
            },
            Instruction::ReturnToBattlefield,
            Instruction::Skip(1),
            Instruction::ReturnToHand,
        ],
    }],
    ..CardRules::EMPTY
};

fn attack(game: &mut Game, source: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn goblin_count(game: &Game) -> usize {
    game.state
        .objects
        .iter()
        .filter(|object| object.card == GOBLIN && object.zone == Zone::Battlefield)
        .count()
}

struct ClearZoneRedirect;
impl Drop for ClearZoneRedirect {
    fn drop(&mut self) {
        zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|rule| rule.set(None));
    }
}

#[test]
fn a_private_nonland_look_and_an_unsuccessful_actual_entry_both_create_a_token() {
    let _rules = fixture_rules::activate(&[(SOURCE, &RULIK)]);
    let _redirect = ClearZoneRedirect;
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, SOURCE, Zone::Battlefield);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let nonland = put(&mut game, player, "Opt", Zone::Library);
    let mut land_game = game.clone();
    land_game.move_object(nonland, Zone::Graveyard);

    attack(&mut game, source);
    resolve_top(&mut game);
    let owner = game.observe(player).library_selection.unwrap();
    assert_eq!(owner.remaining[0].id, nonland);
    assert!(owner.candidates.is_empty());
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: nonland });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(goblin_count(&game), 1);
    assert_eq!(
        game.private_library_top(player, player),
        Some(game.object_ref(nonland))
    );
    assert!(game.private_library_top(player.other(), player).is_none());

    attack(&mut land_game, source);
    resolve_top(&mut land_game);
    let mut declined = land_game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    assert_eq!(goblin_count(&declined), 1);
    assert_eq!(declined.object_view(land).zone, Zone::Library);

    act(&mut land_game, Action::SelectLibrary { card: land });
    let mut redirected = land_game.clone();
    act(&mut land_game, Action::FinishLibrarySelection);
    assert_eq!(goblin_count(&land_game), 0);
    assert!(land_game.on_battlefield(land));
    assert!(land_game.object_view(land).tapped);
    zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE
        .with(|rule| rule.set(Some(redirected.object_ref(land))));
    act(&mut redirected, Action::FinishLibrarySelection);
    assert_eq!(redirected.object_view(land).zone, Zone::Exile);
    assert_eq!(goblin_count(&redirected), 1);
}

#[test]
fn hand_deployment_samples_counters_after_placement_or_departure_and_filters_artifacts() {
    let _rules = fixture_rules::activate(&[(SOURCE, &JHOIRA)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, SOURCE, Zone::Battlefield);
    let one = put(&mut game, player, "Gingerbrute", Zone::Hand);
    let two = put(&mut game, player, "Swiftfoot Boots", Zone::Hand);
    let large = put(&mut game, player, "The Endstone", Zone::Hand);
    let nonartifact = put(&mut game, player, "Bear Cub", Zone::Hand);
    let rival = put(&mut game, player.other(), "Gingerbrute", Zone::Hand);
    game.add_counter(source, CounterKind::Ingenuity, 1);
    act(
        &mut game,
        Action::Activate {
            card: source,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    let mut departed = game.clone();
    departed.move_object(source, Zone::Hand);
    departed.move_objects_raw(&[source], Zone::Battlefield);

    resolve_top(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Ingenuity), 3);
    let choice = |game: &Game, card| Action::PutHandPermanent {
        object: game.object_ref(card),
    };
    assert!(game.observe(player.other()).effect_choice.is_none());
    for card in [large, nonartifact, rival] {
        let action = choice(&game, card);
        reject(&mut game, action);
    }
    game.add_counter(source, CounterKind::Ingenuity, 10);
    let oversized = choice(&game, large);
    reject(&mut game, oversized);
    let valid = choice(&game, two);
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == valid)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, valid);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert!(game.on_battlefield(two));
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::DeclineHandEntry);
    assert_eq!(indexed.object_view(two).zone, Zone::Hand);

    resolve_top(&mut departed);
    assert_eq!(departed.counter_count(source, CounterKind::Ingenuity), 0);
    let too_much = choice(&departed, two);
    reject(&mut departed, too_much);
    let valid = choice(&departed, one);
    act(&mut departed, valid);
    assert!(departed.on_battlefield(one));
}

#[test]
fn the_cast_trigger_reads_live_domain_and_does_not_fall_through_after_a_redirect() {
    let _rules = fixture_rules::activate(&[(SOURCE, &BORTUK)]);
    let _redirect = ClearZoneRedirect;
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Forest", Zone::Battlefield);
    let target = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let source = spawn(&mut game, player, SOURCE, Zone::Hand);
    cast(&mut game, source, None);
    resolve_top(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );

    let mut enough = game.clone();
    put(&mut enough, player, "Island", Zone::Battlefield);
    let mut redirected = enough.clone();
    resolve_top(&mut enough);
    assert!(enough.on_battlefield(target));
    resolve_top(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Hand);
    zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE
        .with(|rule| rule.set(Some(redirected.object_ref(target))));
    resolve_top(&mut redirected);
    assert_eq!(redirected.object_view(target).zone, Zone::Exile);
}

#[test]
fn the_attack_uses_latest_departure_power_for_both_the_look_and_the_spell_limit() {
    let _rules = fixture_rules::activate(&[(SOURCE, &FLAMESAGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, SOURCE, Zone::Battlefield);
    let nonspell = put(&mut game, player, "Forest", Zone::Library);
    let fitting = put(&mut game, player, "Divination", Zone::Library);
    let oversized = spawn(
        &mut game,
        player,
        Card::from_name("Breach the Multiverse").unwrap(),
        Zone::Library,
    );
    let first = put(&mut game, player, "Opt", Zone::Library);
    attack(&mut game, source);

    let mut zero = game.clone();
    zero.state.objects[source as usize].growth.power = -2;
    assert_eq!(zero.object_view(source).power, 0);
    resolve_top(&mut zero);
    assert!(zero.observe(player).library_selection.is_none());
    assert!(zero.observe(player).resolution_free_casts.is_none());
    assert_eq!(
        zero.state.players[player.index()].library.last(),
        Some(&first)
    );

    game.state.objects[source as usize].growth.power = 2;
    game.move_object(source, Zone::Hand);
    game.move_objects_raw(&[source], Zone::Battlefield);
    assert_eq!(game.object_view(source).power, 2);
    resolve_top(&mut game);
    let look = game.observe(player).library_selection.unwrap();
    assert_eq!(
        look.remaining
            .iter()
            .map(|card| card.id)
            .collect::<Vec<_>>(),
        [first, oversized, fitting, nonspell]
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: oversized });
    reject(&mut game, Action::SelectLibrary { card: nonspell });
    act(&mut game, Action::SelectLibrary { card: fitting });
    act(&mut game, Action::FinishLibrarySelection);
    let offer = game.observe(player).resolution_free_casts.unwrap();
    assert_eq!(offer.origin, Zone::Exile);
    assert_eq!(offer.remaining, [game.object_ref(fitting)]);
    assert_eq!(game.object_view(fitting).zone, Zone::Exile);
    assert!(
        game.state.players[player.index()].library[..3]
            .iter()
            .all(|id| [first, oversized, nonspell].contains(id))
    );
}
