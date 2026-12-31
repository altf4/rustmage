use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const PLAYER_WARD: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayerHexproof],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::PreventCreatureDamageToController(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn player_ward_prevents_creature_damage_from_either_side_but_only_to_its_controller() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PLAYER_WARD)]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(opponent);
    put(&mut game, controller, "Mind Stone", Zone::Battlefield);
    let own = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, opponent, "Shock", Zone::Hand);
    let walker = put(
        &mut game,
        controller,
        "Jace, Wielder of Mysteries",
        Zone::Battlefield,
    );

    game.add_counter(walker, CounterKind::Loyalty, 4);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(controller),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);

    let previously_creature = game.damage_source(enemy);
    game.move_object(enemy, Zone::Graveyard);
    let hits = [
        (game.damage_source(own), Target::Player(controller), true),
        (previously_creature, Target::Player(controller), false),
        (game.damage_source(spell), Target::Player(controller), false),
        (game.damage_source(own), Target::Player(opponent), false),
        (game.damage_source(own), Target::Card(walker), false),
    ]
    .map(|(source, target, combat)| DamageEvent {
        source,
        target,
        combat,
        preventable: true,
        amount: 2,
    });
    game.apply_damage_batch(&hits);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.state.players[controller.index()].life, 16);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 0);
}

const ATTACK_ALONE_GROWTH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacksAlone,
        &[Instruction::Grow {
            subject: Subject::Attached,
            amount: AmountValue::CountExceptSubject {
                filter: CountFilter::controlled(CREATURE_KIND),
                subject: Subject::Attached,
            },
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};

#[test]
fn attacking_equipment_samples_other_creatures_relative_to_the_original_bearer() {
    let card = Card::from_name("Bonesplitter").unwrap();
    let _rules = fixture_rules::activate(&[(card, &ATTACK_ALONE_GROWTH)]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    let equipment = put(&mut game, controller, "Bonesplitter", Zone::Battlefield);
    let attacker = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(attacker)));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;

    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(attacker), controller.other());
    settle(&mut stolen);
    assert_eq!(stats(&stolen, attacker), (3, 3));

    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(other)));
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (3, 3));
    assert_eq!(stats(&game, other), (2, 2));
}

const STORAGE: CardRules = CardRules {
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Storage,
                1,
            )],
        ),
        ActivatedAbility::tap(&[
            Instruction::SourceCounterCost {
                kind: CounterKind::Storage,
            },
            Instruction::add_mana(
                ManaUnit::Colorless,
                AmountValue::PaidSourceCounterQuantity(CounterKind::Storage),
            ),
        ]),
    ],
    ..CardRules::EMPTY
};

fn announce_storage(card: CardId) -> Action {
    Action::AnnounceMana {
        card,
        ability: 2,
        counter_payment: Counters::default(),
        production: [0; 6],
    }
}

fn finish_storage_payment(game: &mut Game, source: CardId) {
    if !game.object_view(source).tapped {
        pay(game);
    }
}

#[test]
fn a_variable_counter_mana_activation_pays_only_the_chosen_exact_amount() {
    let land = Card::from_name("Rogue's Passage").unwrap();
    let _rules = fixture_rules::activate(&[(land, &STORAGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Rogue's Passage", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    game.add_counter(source, CounterKind::Storage, 3);
    let direct = |paid: u32, produced| Action::ActivateMana {
        card: source,
        ability: 2,
        payment: [0; 6],
        counter_payment: Counters::of(CounterKind::Storage, u64::from(paid)),
        production: [0, 0, 0, 0, 0, produced],
    };
    let mut zero = game.clone();
    act(&mut zero, direct(0, 0));
    assert!(zero.object_view(source).tapped);
    assert_eq!(zero.state.players[player.index()].mana, [0; 6]);
    assert_eq!(zero.counter_count(source, CounterKind::Storage), 3);
    reject(&mut game, direct(1, 2));
    reject(&mut game, direct(4, 4));

    let spell = put(&mut game, player, "Matter Reshaper", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, direct(0, 0));
    reject(&mut game, direct(1, 1));
    let snapshot = game.snapshot();
    let announce = announce_storage(source);
    let address = game
        .legal_actions()
        .iter()
        .position(|a| *a == announce)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, game.revision(), address)
        .unwrap();
    act(&mut game, announce);
    assert!(indexed.snapshot() == game.snapshot());
    let domain = game.source_counter_choice().unwrap();
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 0 });
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 1 });
    assert_eq!(
        (domain.source, domain.kind, domain.minimum, domain.maximum),
        (game.object_ref(source), CounterKind::Storage, 3, 3)
    );
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 3 });
    finish_storage_payment(&mut game, source);
    assert_eq!(game.counter_count(source, CounterKind::Storage), 0);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 0, 3]);
    pay(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);

    game.restore(&snapshot).unwrap();
    act(&mut game, direct(3, 3));
    pay(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    assert_eq!(game.counter_count(source, CounterKind::Storage), 0);
}

#[test]
fn a_large_counter_mana_domain_accepts_exact_raw_payments_without_enumerating_them() {
    let land = Card::from_name("Rogue's Passage").unwrap();
    let _rules = fixture_rules::activate(&[(land, &STORAGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Rogue's Passage", Zone::Battlefield);
    let storage = u64::from(u32::MAX) + 13;
    game.add_counter(source, CounterKind::Storage, storage);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut game, announce_storage(source));
    assert_eq!(
        game.source_counter_choice().unwrap().maximum,
        u64::from(u32::MAX - 3)
    );
    assert!(game.legal_actions().len() <= 5);
    reject(
        &mut game,
        Action::ChooseSourceCounterAmount { amount: storage },
    );
    let amount = 20_000_000;
    act(&mut game, Action::ChooseSourceCounterAmount { amount });
    finish_storage_payment(&mut game, source);
    assert_eq!(
        game.state.players[player.index()].mana,
        [0, 0, 0, 0, 0, amount as u32 + 3]
    );
    assert_eq!(
        game.counter_count(source, CounterKind::Storage),
        storage - amount
    );
    assert!(game.state.stack.is_empty());
}
