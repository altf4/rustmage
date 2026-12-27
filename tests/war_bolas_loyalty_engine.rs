//! Loyalty abilities acquired from effective battlefield planeswalkers.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const PLAYER: Player = Player::P0;
const INHERITOR: &str = "Mordenkainen";
const SHARER: &str = "Kasmina, Enigma Sage";
const DONOR: &str = "Chandra, Awakened Inferno";
const OTHER: &str = "Chandra, Flame's Fury";
const RED: Mana = [0, 0, 0, 1, 0, 0];

const ACT: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const fn loyalty(value: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(value),
        ..ActivationCost::ZERO
    }
}
const INHERITOR_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::InheritOtherPlaneswalkerLoyaltyAbilities],
    }],
    activated: &[ActivatedAbility {
        cost: loyalty(1),
        sorcery: true,
        ..ACT
    }],
    ..CardRules::EMPTY
};
const SHARER_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities],
    }],
    activated: &[ActivatedAbility {
        cost: loyalty(2),
        sorcery: true,
        ..ACT
    }],
    ..CardRules::EMPTY
};
const WALKER_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: loyalty(0),
            sorcery: true,
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Loyalty,
                minimum: 6,
            },
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
            ],
            ..ACT
        },
        ACT,
    ],
    ..CardRules::EMPTY
};
const MANA_DONOR_RULES: CardRules = CardRules {
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: RED,
                mana_component: true,
                ..loyalty(-2)
            },
            sorcery: true,
            program: &[
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::Loyalty,
                    amount: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 3),
            ],
            ..ACT
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(RED))],
            ..ACT
        },
    ],
    ..WALKER_RULES
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, player: Player, name: &str, counters: u64) -> CardId {
    let id = put(game, player, name, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, counters);
    id
}

fn rows(game: &Game, receiver: CardId) -> Vec<InheritedAbilityView> {
    game.observe(PLAYER)
        .inherited_abilities
        .into_iter()
        .filter(|row| row.source == game.object_ref(receiver))
        .collect()
}

fn find_row(game: &Game, source: CardId, donor: CardId, ability: u16) -> InheritedAbilityView {
    rows(game, source)
        .into_iter()
        .find(|row| row.donor == game.object_ref(donor) && row.ability == ability)
        .unwrap()
}

fn announce(row: InheritedAbilityView) -> Action {
    Action::AnnounceInheritedAbility {
        source: row.source,
        slot: row.slot,
        counter_payment: Counters::default(),
    }
}

fn native(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn fork_action(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn inheritance_uses_effective_planeswalkers_and_current_loyalty_abilities_on_both_sides() {
    let inheritor = named(INHERITOR);
    let donor = named(DONOR);
    let sharer = named(SHARER);
    let _rules = fixture_rules::activate(&[
        (inheritor, &INHERITOR_RULES),
        (donor, &WALKER_RULES),
        (sharer, &SHARER_RULES),
        (named("Hill Giant"), &WALKER_RULES),
    ]);
    let mut game = scenario(PLAYER);
    let source = walker(&mut game, PLAYER, INHERITOR, 7);
    let friendly = walker(&mut game, PLAYER, DONOR, 5);
    let opposing = walker(&mut game, PLAYER.other(), DONOR, 5);
    let sharing = walker(&mut game, PLAYER, SHARER, 5);
    put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    put(&mut game, PLAYER.other(), DONOR, Zone::Graveyard);
    let land = put(&mut game, PLAYER, "Mountain", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: land });

    let exact = |g: &Game| {
        rows(g, source)
            .into_iter()
            .filter(|row| row.definition == donor)
            .map(|row| (row.donor, row.ability))
            .collect::<Vec<_>>()
    };
    let cohorts = rows(&game, source);
    assert!(!cohorts.is_empty());
    assert!(cohorts.iter().all(|row| row.donor.card != source));
    assert_eq!(
        exact(&game),
        [
            (game.object_ref(friendly), 0),
            (game.object_ref(opposing), 0)
        ]
    );
    let mut shared_donors: Vec<_> = cohorts
        .iter()
        .filter(|row| row.definition == sharer)
        .map(|row| row.donor.card)
        .collect();
    shared_donors.sort_unstable();
    assert_eq!(shared_donors, [friendly, sharing, sharing]);
    let keep = find_row(&game, source, friendly, 0);
    let lose = find_row(&game, source, opposing, 0);
    assert_ne!(keep.slot, lose.slot);
    let mut phased = game.clone();
    phased.phase_out_batch(&[opposing]);
    reject(&mut phased, announce(lose));
    assert_eq!(find_row(&phased, source, friendly, 0), keep);

    let suppress = |g: &mut Game, id| {
        let exact = g.object_ref(id);
        let by = g.object_ref(source);
        g.remove_abilities_exact(&[exact], by, PLAYER, AnimationDuration::EndOfTurn);
    };
    let mut muted_donor = game.clone();
    suppress(&mut muted_donor, opposing);
    reject(&mut muted_donor, announce(lose));
    assert_eq!(find_row(&muted_donor, source, friendly, 0), keep);
    let mut muted_recipient = game.clone();
    suppress(&mut muted_recipient, source);
    reject(&mut muted_recipient, announce(keep));
    assert!(rows(&muted_recipient, source).is_empty());

    game.move_object(opposing, Zone::Exile);
    game.move_object(opposing, Zone::Battlefield);
    game.add_counter(opposing, CounterKind::Loyalty, 5);
    let new = find_row(&game, source, opposing, 0);
    assert_ne!(new.donor, lose.donor);
    assert_ne!(new.slot, lose.slot);
    reject(&mut game, announce(lose));
    assert_eq!(find_row(&game, source, friendly, 0), keep);
}

#[test]
fn inherited_variable_loyalty_uses_the_receivers_guard_counters_controller_and_limit() {
    let _rules = fixture_rules::activate(&[
        (named(INHERITOR), &INHERITOR_RULES),
        (named(DONOR), &WALKER_RULES),
    ]);
    let mut game = scenario(PLAYER);
    let source = walker(&mut game, PLAYER, INHERITOR, 7);
    let donor = walker(&mut game, PLAYER.other(), DONOR, 2);
    let action = announce(find_row(&game, source, donor, 0));
    let mut too_few = game.clone();
    too_few.pay_counters(source, &Counters::of(CounterKind::Loyalty, 2));
    too_few.add_counter(donor, CounterKind::Loyalty, 7);
    reject(&mut too_few, action.clone());

    let mut used_native = game.clone();
    act(&mut used_native, native(source, 0));
    pay(&mut used_native);
    settle(&mut used_native);
    reject(&mut used_native, action.clone());

    fork_action(&mut game, action.clone());
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 8 });
    fork_action(&mut game, Action::ChooseSourceCounterAmount { amount: 3 });
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        game.object_ref(source)
    );
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(game.counter_count(donor, CounterKind::Loyalty), 2);
    assert_eq!(game.state.players[PLAYER.index()].life, 23);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 20);
    reject(&mut game, native(source, 0));
    reject(&mut game, action);
}

#[test]
fn announcement_retains_its_exact_ability_when_its_donor_is_sacrificed_for_mana() {
    let _rules = fixture_rules::activate(&[
        (named(INHERITOR), &INHERITOR_RULES),
        (named(DONOR), &MANA_DONOR_RULES),
        (named(OTHER), &WALKER_RULES),
    ]);
    let mut game = scenario(PLAYER);
    let source = walker(&mut game, PLAYER, INHERITOR, 7);
    let donor = walker(&mut game, PLAYER, DONOR, 5);
    let other = walker(&mut game, PLAYER.other(), OTHER, 3);
    game.state.players[PLAYER.index()].mana = [0; 6];
    let row = find_row(&game, source, donor, 0);
    let keep = find_row(&game, source, other, 0);
    fork_action(&mut game, announce(row));
    let mana = game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::AnnounceMana { card, ability: 1, .. } | Action::ActivateMana { card, ability: 1, .. } if *card == donor)
    }).expect("the donor pays for the announced loyalty ability");
    fork_action(&mut game, mana);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(find_row(&game, source, other, 0), keep);
    pay(&mut game);
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, game.object_ref(source));
    assert_eq!(packet.borrowed_slot, Some(row.slot));
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 6);
    assert_eq!(game.counter_count(other, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[PLAYER.index()].life, 23);
    reject(&mut game, announce(row));
    reject(&mut game, announce(keep));
}
