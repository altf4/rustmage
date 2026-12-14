use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OWN_TURN: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Own,
            guard: StepGuard::Always,
            amount: SpellReductionAmount::Mana(ManaCost {
                generic: 2,
                colored: [0, 2, 0, 0, 0, 0],
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const PRIOR_CAST: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Any,
            guard: StepGuard::Expression {
                value: StatValue::InstantSorcerySpellsCastThisTurn,
                minimum: Some(1),
                maximum: None,
            },
            amount: SpellReductionAmount::Mana(ManaCost {
                generic: 2,
                colored: [0, 1, 0, 0, 0, 0],
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const TAX_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellTax(2)],
}];

const TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: TAX_GROUP,
    extras: &CardExtras {
        static_ability_groups: TAX_GROUP,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const NOOP: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};

const FLYING_CREATURES: CastFilter = CastFilter::CreatureWithKeyword(Keywords::FLYING);
const FLYER_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: FLYING_CREATURES,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Fixed(1),
};
const FLYER_DISCOUNT_WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, FLYER_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[FLYER_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn own_turn_reduction_spills_unused_blue_into_generic_after_tax() {
    let spell = Card::from_name("Aetherize").unwrap();
    let tax = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &OWN_TURN), (tax, &TAX)]);
    let player = Player::P0;

    let mut game = scenario(player);
    spawn(&mut game, player.other(), tax, Zone::Battlefield);
    let card = spawn(&mut game, player, spell, Zone::Hand);
    let announce = Action::AnnounceCast { card };
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut game, announce.clone());

    game.state.players[player.index()].mana[5] = 2;
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &announce)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, announce.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0; 6]);
    assert_eq!(domain.generic, 2);
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, announce.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);

    let mut off_turn = scenario(player.other());
    act(&mut off_turn, Action::Pass);
    let card = spawn(&mut off_turn, player, spell, Zone::Hand);
    let announce = Action::AnnounceCast { card };
    off_turn.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut off_turn, announce.clone());
    off_turn.state.players[player.index()].mana = [0, 1, 0, 0, 0, 3];
    act(&mut off_turn, announce);
    let domain = off_turn.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0, 1, 0, 0, 0, 0]);
    assert_eq!(domain.generic, 3);
    pay(&mut off_turn);
}

#[test]
fn mixed_reduction_requires_a_committed_instant_or_sorcery_from_the_caster() {
    let creature = Card::from_name("Shipwreck Dowser").unwrap();
    let instant = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &PRIOR_CAST), (instant, &NOOP)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, creature, Zone::Hand);
    let announce = Action::AnnounceCast { card };
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut game, announce.clone());

    let other_instant = spawn(&mut game, player.other(), instant, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, other_instant, None);
    settle(&mut game);
    reject(&mut game, announce.clone());

    let first_cast = spawn(&mut game, player, instant, Zone::Hand);
    game.state.players[player.index()].mana[1] = 2;
    act(&mut game, Action::AnnounceCast { card: first_cast });
    assert_eq!(
        game.state.players[player.index()].instant_sorcery_cast_this_turn,
        0
    );
    pay(&mut game);
    assert_eq!(
        game.state.players[player.index()].instant_sorcery_cast_this_turn,
        1
    );
    settle(&mut game);

    act(&mut game, announce);
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0, 1, 0, 0, 0, 0]);
    assert_eq!(domain.generic, 1);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn flying_creature_discount_qualifies_the_cast_face_in_funding_and_payment() {
    let provider = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(provider, &FLYER_DISCOUNT_WATCHER)]);
    let player = Player::P0;
    let opponent = player.other();
    let winged = Card::from_name("Faerie Mastermind").unwrap();
    let vehicle = Card::from_name("High-Speed Hoverbike").unwrap();
    let grounded = Card::from_name("Bear Cub").unwrap();
    assert!(winged.is_creature() && FLYING_CREATURES.matches(winged));
    assert!(!vehicle.is_creature() && vehicle.keywords().contains(Keywords::FLYING));
    assert!(!FLYING_CREATURES.matches(vehicle));
    assert!(!FLYING_CREATURES.matches(grounded));

    let mut shared = scenario(player);
    spawn(&mut shared, player, provider, Zone::Battlefield);
    let island = put(&mut shared, player, "Island", Zone::Battlefield);
    let flyer = spawn(&mut shared, player, winged, Zone::Hand);
    shared.state.players[player.index()].mana = [0; 6];
    let announcement = Action::AnnounceCast { card: flyer };
    let mut without_island = shared.clone();
    without_island.move_object(island, Zone::Graveyard);
    reject(&mut without_island, announcement.clone());
    act(&mut shared, announcement);
    act(&mut shared, Action::TapMana { card: island });
    let domain = shared.mana_payment_domain().unwrap();
    assert_eq!((domain.required, domain.generic), ([0, 1, 0, 0, 0, 0], 0));
    pay(&mut shared);
    assert_eq!(
        shared.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 1, 0, 0, 0, 0]
    );
    settle(&mut shared);
    assert_eq!(shared.object_view(flyer).zone, Zone::Battlefield);

    for (caster, definition, without_generic, expected_generic) in [
        (player, vehicle, [0, 0, 0, 0, 0, 1], 2),
        (player, grounded, [0, 0, 0, 0, 1, 0], 1),
        (opponent, winged, [0, 1, 0, 0, 0, 0], 1),
    ] {
        let mut game = scenario(caster);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let card = spawn(&mut game, caster, definition, Zone::Hand);
        let announcement = Action::AnnounceCast { card };
        game.state.players[caster.index()].mana = without_generic;
        reject(&mut game, announcement.clone());
        game.state.players[caster.index()].mana[5] += 1;
        act(&mut game, announcement);
        assert_eq!(
            game.mana_payment_domain().unwrap().generic,
            expected_generic
        );
        pay(&mut game);
    }

    let mut double_faced = scenario(player);
    spawn(&mut double_faced, player, provider, Zone::Battlefield);
    let alrund = put(
        &mut double_faced,
        player,
        "Alrund, God of the Cosmos // Hakka, Whispering Raven",
        Zone::Hand,
    );
    double_faced.state.players[player.index()].mana = [0, 2, 0, 0, 0, 2];
    reject(&mut double_faced, Action::AnnounceCast { card: alrund });
    double_faced.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut double_faced, Action::AnnounceBack { card: alrund });
    assert_eq!(double_faced.mana_payment_domain().unwrap().generic, 0);
    pay(&mut double_faced);
    settle(&mut double_faced);
    assert_eq!(
        double_faced.object_view(alrund).name,
        "Hakka, Whispering Raven"
    );
}
