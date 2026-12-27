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

const RAID_CLONE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &rustmage_core::cards::authored::CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldAfterAttacking,
            ..EntryCopyOptions::DEFAULT
        }),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn raid_clone_uses_the_prospective_controller_and_needs_an_actual_attack() {
    let clone = Card::from_name("Hill Giant").unwrap();
    let donor_card = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[(clone, &RAID_CLONE), (donor_card, &HEXPROOF)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let donor = spawn(&mut game, other, donor_card, Zone::Battlefield);
    assert!(game.keywords(donor).contains(Keywords::HEXPROOF));
    let entrant = spawn(&mut game, player, clone, Zone::Hand);

    let mut unraided = game.clone();
    cast(&mut unraided, entrant, None);
    settle(&mut unraided);
    assert_eq!(unraided.object_view(entrant).card, clone);

    declare(&mut game, &[attacker]);
    game.begin_step(Step::Main2);
    game.give_priority();
    let mut opponent_gets_entrant = game.clone();
    let mut entry = opponent_gets_entrant.entry_move(entrant, Zone::Battlefield, false);
    entry.controller = other;
    opponent_gets_entrant.stage_entries(vec![entry], None);
    assert!(!opponent_gets_entrant.advance_entries());
    assert_eq!(opponent_gets_entrant.object_view(entrant).card, clone);

    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(matches!(game.state.pending, Pending::EntryCopy { .. }));
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseEntryCopy { object: None });
    assert_eq!(decline.object_view(entrant).card, clone);
    let donor = game.object_ref(donor);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(donor),
        },
    );
    assert_eq!(
        game.object_view(entrant).card,
        game.object_view(donor.card).card
    );
    assert_eq!(game.object_view(entrant).controller, player);
}
