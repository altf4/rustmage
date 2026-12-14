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
