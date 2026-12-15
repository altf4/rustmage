//! Triggered production and restricted spending through the regular funding solver.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const TWO_COLORLESS: Mana = [0, 0, 0, 0, 0, 2];
const MIXED: Mana = [0, 1, 0, 0, 0, 1];

const BONUS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledNonlandTapManaBonus],
    }],
    ..CardRules::EMPTY
};
const MIXED_TAP: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    program: &[Instruction::AddMana(ManaProduction::Tagged {
        production: &ManaProduction::Fixed(MIXED),
        quality: &ManaQuality {
            restriction: ManaRestriction::ArtifactSpell,
            spell_bonus: ManaSpellBonus::None,
            retention: ManaRetention::Step,
        },
    })],
};
const MIXED_PRODUCER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        MIXED_TAP,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            ..MIXED_TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(TWO_COLORLESS))],
            ..MIXED_TAP
        },
    ],
    ..CardRules::EMPTY
};

fn direct_mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn announce_mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::AnnounceMana {
        card,
        ability,
        counter_payment: Counters::default(),
        production,
    }
}

fn owned(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn sacrificed_nonland_bonus_is_independent_of_base_restrictions_and_funds_its_parent() {
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &BONUS),
        (Card::HillGiant, &MIXED_PRODUCER),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let provider = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let producer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let producer_ref = game.object_ref(producer);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    let mut missing = game.clone();
    missing.move_object(provider, Zone::Graveyard);
    reject(&mut missing, Action::AnnounceCast { card: spell });
    let mut unrestricted = game.clone();
    act(&mut unrestricted, direct_mana(producer, 0, MIXED));
    reject(&mut unrestricted, Action::ChooseMana { production: GREEN });
    act(
        &mut unrestricted,
        Action::ChooseMana {
            production: COLORLESS,
        },
    );
    assert_eq!(
        unrestricted.available_mana(p, mana_lots::Purpose::Other),
        COLORLESS
    );

    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, direct_mana(producer, 1, MIXED));
    act(&mut game, direct_mana(producer, 0, MIXED));
    assert_eq!(game.object_view(producer).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(p).mana_tap_bonus_source,
        Some(game.object_ref(provider))
    );
    reject(
        &mut game,
        Action::ChooseMana {
            production: COLORLESS,
        },
    );
    owned(&mut game, Action::ChooseMana { production: BLUE });
    let lots = game.mana_lots(p);
    assert!(
        lots.iter()
            .any(|lot| lot.quality.producer == Some(producer_ref)
                && lot.quality.restriction == mana_lots::ManaRestrictionView::ArtifactSpell
                && lot.amounts == MIXED.map(u128::from))
    );
    assert!(lots.iter().any(
        |lot| lot.quality.producer == Some(game.object_ref(provider))
            && lot.quality.restriction == mana_lots::ManaRestrictionView::Unrestricted
            && lot.amounts == BLUE.map(u128::from)
    ));
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, MIXED);
    assert_eq!(game.available_mana(p, mana_lots::Purpose::Other), [0; 6]);
}

#[test]
fn repeated_providers_count_once_per_nonland_tap_and_ignore_nontap_sources() {
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &BONUS),
        (Card::HillGiant, &MIXED_PRODUCER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    for _ in 0..2 {
        spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    }
    let creature = spawn(&mut game, p, Card::LlanowarElves, Zone::Battlefield);
    let land = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let mixed = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    act(&mut game, Action::TapMana { card: land });
    assert_eq!(game.state.players[p.index()].mana, GREEN);
    act(&mut game, Action::TapMana { card: creature });
    assert_eq!(game.state.players[p.index()].mana[4], 4);
    let mut nontap = game.clone();
    act(&mut nontap, direct_mana(mixed, 1, MIXED));
    assert_eq!(nontap.state.pending, Pending::Priority);
    assert_eq!(nontap.state.players[p.index()].mana, [0, 1, 0, 0, 4, 1]);
    act(&mut game, announce_mana(mixed, 2, TWO_COLORLESS));
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 4, 4]);
}

const EXILE_MANA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(COLORLESS),
            quality: &ManaQuality {
                restriction: ManaRestriction::ColoredSpellWithoutX,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..MIXED_TAP
    }],
    ..CardRules::EMPTY
};

fn exile_cost(game: &mut Game, source: CardId, fuel: CardId) {
    act(game, announce_mana(source, 0, COLORLESS));
    let object = game.object_ref(fuel);
    owned(game, Action::ChooseAdditionalCost { object });
    pay(game);
    assert_eq!(game.object_view(fuel).zone, Zone::Exile);
    assert!(!game.object_view(source).tapped);
    assert!(game.state.stack.is_empty());
}

#[test]
fn repeated_graveyard_exiles_provide_exact_colored_spell_funding_without_using_the_stack() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &EXILE_MANA), (Card::GoblinPiker, &BONUS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = BLUE;
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let foreign = spawn(&mut game, p.other(), Card::Forest, Zone::Graveyard);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    reject(&mut game, announce_mana(source, 0, COLORLESS));
    let first = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let second = spawn(&mut game, p, Card::Island, Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    exile_cost(&mut game, source, first);
    assert_eq!(game.state.players[p.index()].mana, MIXED);
    let mut invalid = game.clone();
    act(&mut invalid, announce_mana(source, 0, COLORLESS));
    for id in [foreign, first] {
        let object = invalid.object_ref(id);
        reject(&mut invalid, Action::ChooseAdditionalCost { object });
    }
    exile_cost(&mut game, source, second);
    assert_eq!(game.state.players[p.index()].mana, [0, 1, 0, 0, 0, 2]);
    assert_eq!(game.available_mana(p, mana_lots::Purpose::Other), BLUE);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn a_colored_spell_only_lot_excludes_activations_colorless_spells_and_printed_x() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &EXILE_MANA)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    for _ in 0..2 {
        let fuel = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
        exile_cost(&mut game, source, fuel);
    }
    game.move_object(source, Zone::Exile);
    let artifact = put(&mut game, p, "Barkform Harvester", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: artifact });
    let ability = put(&mut game, p, "Spectral Sailor", Zone::Battlefield);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: ability,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let hydra = put(&mut game, p, "Wildwood Scourge", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: hydra });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 1
        }]
    );
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, TWO_COLORLESS);
}
