use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PATH_KEYWORDS: Keywords = Keywords::FIRST_STRIKE
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::VIGILANCE)
    .union(Keywords::HASTE);
const WATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureWithAnyKeywordAttackDeclarationAtLeast {
            keywords: PATH_KEYWORDS,
            minimum: 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const TWO_KEYWORDS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
const ONE_KEYWORD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    ..CardRules::EMPTY
};
const HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
const CANNOT_DESTROY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyRandomCreatureThatAttackedThisTurn],
    ),
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn declaration_keyword_union_counts_each_attacker_once() {
    let opt = Card::from_name("Opt").unwrap();
    let other = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (opt, &WATCH),
        (Card::GrizzlyBears, &TWO_KEYWORDS),
        (other, &ONE_KEYWORD),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, opt, Zone::Battlefield);
    let both = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let first_strike = spawn(&mut game, player, other, Zone::Battlefield);
    let mut only_one = game.clone();
    declare(&mut only_one, &[both]);
    assert!(only_one.state.stack.is_empty());

    let life = game.state.players[player.index()].life;
    declare(&mut game, &[both, first_strike]);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life + 1);
}

#[test]
fn random_destruction_is_untargeted_and_uses_exact_declaration_history() {
    let opt = Card::from_name("Opt").unwrap();
    let other = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (opt, &DESTROY),
        (Card::GrizzlyBears, &HEXPROOF),
        (other, &CANNOT_DESTROY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let angel = spawn(&mut game, player, other, Zone::Battlefield);
    let undeclared = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, player, opt, Zone::Hand);
    declare(&mut game, &[bear, angel]);
    game.remove_from_combat(bear, game.object_ref(bear));

    let mut only_hexproof = game.clone();
    only_hexproof.move_object(angel, Zone::Hand);
    only_hexproof.move_object(angel, Zone::Battlefield);
    cast(&mut only_hexproof, spell, None);
    settle(&mut only_hexproof);
    assert_eq!(only_hexproof.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(only_hexproof.object_view(angel).zone, Zone::Battlefield);
    assert_eq!(
        only_hexproof.object_view(undeclared).zone,
        Zone::Battlefield
    );

    game.move_object(bear, Zone::Hand);
    game.move_object(bear, Zone::Battlefield);
    cast(&mut game, spell, None);
    let checkpoint = game.snapshot();
    let mut replay = game.clone();
    settle(&mut game);
    replay.restore(&checkpoint).unwrap();
    settle(&mut replay);
    assert_eq!(game.snapshot(), replay.snapshot());
    assert_eq!(game.object_view(angel).zone, Zone::Battlefield);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(game.object_view(undeclared).zone, Zone::Battlefield);
}
