//! Live creature cohorts for draw recipients and combat permission.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::IntrinsicKeywords(Keywords::DEFENDER)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackWithoutDefenderIf(
                StatValue::AtLeast {
                    value: &StatValue::ControlledCreatureCounterTotal,
                    minimum: 2,
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};

const DRAW_THEN_DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::ControllingMulticoloredCreature, 1),
            Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const DRAW_REPLACEMENT: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDraw],
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn controlled_creature_total_counts_each_counter_and_keeps_defender() {
    let _fixture = fixture_rules::activate(&[(card("Bear Cub"), &DEFENDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing_bearer = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Plains", Zone::Battlefield);
    game.add_counter(land, CounterKind::Charge, 2);
    game.add_counter(opposing_bearer, CounterKind::Shield, 2);
    game.add_counter(bearer, CounterKind::Shield, 1);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    let attack = Action::Attack { card: source };
    reject(&mut game, attack.clone());

    let mut split = game.clone();
    split.add_counter(source, CounterKind::PlusOne, 1);
    assert!(split.legal_actions().contains(&attack));
    assert!(split.keywords(source).contains(Keywords::DEFENDER));
    split.phase_out_batch(&[bearer]);
    reject(&mut split, attack.clone());

    game.add_counter(bearer, CounterKind::Shield, 1);
    assert!(game.legal_actions().contains(&attack));
    let mut stolen = game.clone();
    stolen.record_control(stolen.object_ref(bearer), player.other(), None);
    reject(&mut stolen, attack.clone());
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.attackers[0].card, source);
}

#[test]
fn multicolored_creature_controllers_draw_once_before_the_shared_destruction() {
    let _fixture = fixture_rules::activate(&[
        (card("Day of Judgment"), &DRAW_THEN_DESTROY),
        (card("Ruby, Daring Tracker"), &DRAW_REPLACEMENT),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let ruby = put(&mut game, player, "Ruby, Daring Tracker", Zone::Battlefield);
    let second = put(&mut game, player, "Ghalta and Mavren", Zone::Battlefield);
    let protected = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(protected, CounterKind::Shield, 1);
    let walker = put(&mut game, opponent, "Quintorius Kand", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let spell = put(&mut game, player, "Day of Judgment", Zone::Hand);

    let mut shared = game.clone();
    shared.record_control(shared.object_ref(ruby), opponent, None);
    cast(&mut shared, spell, None);
    settle(&mut shared);
    assert_eq!(
        shared.state.players[player.index()].cards_drawn_this_turn,
        1
    );
    assert_eq!(
        shared.state.players[opponent.index()].cards_drawn_this_turn,
        2
    );

    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );
    assert_eq!(game.object_view(ruby).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(protected, CounterKind::Shield), 0);
    assert_eq!(game.object_view(walker).zone, Zone::Battlefield);
}

const SOLO_EVASION: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureUnblockableWhileAttackingAlone],
    }],
    ..CardRules::EMPTY
};

fn begin_block_choice(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn attachment_evasion_tracks_the_current_attacker_group() {
    let _fixture = fixture_rules::activate(&[(card("Charmed Sleep"), &SOLO_EVASION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let companion = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let aura = put(&mut game, player, "Charmed Sleep", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(attacker)));
    settle(&mut game);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    let block = Action::Block { blocker, attacker };

    act(&mut game, Action::Attack { card: attacker });
    let mut alone = game.clone();
    act(&mut alone, Action::FinishAttackers);
    begin_block_choice(&mut alone);
    reject(&mut alone, block.clone());

    act(&mut game, Action::Attack { card: companion });
    act(&mut game, Action::FinishAttackers);
    let mut reaches_blockers = game.clone();
    begin_block_choice(&mut reaches_blockers);
    assert!(reaches_blockers.legal_actions().contains(&block));

    game.move_object(companion, Zone::Graveyard);
    let mut unattached = game.clone();
    unattached.move_object(aura, Zone::Graveyard);
    begin_block_choice(&mut unattached);
    assert!(unattached.legal_actions().contains(&block));
    begin_block_choice(&mut game);
    reject(&mut game, block);
}
