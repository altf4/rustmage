//! Public, incremental combat declarations with static, attached and temporary rules.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const BODY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn combat(game: &mut Game, attackers: &[CardId]) {
    begin(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    passes(game);
    assert_eq!(game.state.pending, Pending::Blockers);
}

fn block(blocker: CardId, attacker: CardId) -> Action {
    Action::Block { blocker, attacker }
}

#[track_caller]
fn branch(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut alternate = scenario(P);
    alternate.restore(&before).unwrap();
    alternate
        .apply_index(game.actor().unwrap(), alternate.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), before);
    act(game, action);
    assert_eq!(game.snapshot(), alternate.snapshot());
    alternate.restore(&before).unwrap();
    assert_eq!(alternate.snapshot(), before);
}

const ISLANDS: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerBelow(StatValue::Count(
                CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(LAND_KIND)
                },
            )),
        ],
    }],
    ..BODY
};

#[test]
fn dynamic_evasion_counts_current_typed_lands_at_declaration_only() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ISLANDS)]);
    let mut game = scenario(P);
    let attacker = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    put(&mut game, P, "Island", Zone::Battlefield);
    put(&mut game, P, "Hallowed Fountain", Zone::Battlefield);
    put(&mut game, Q, "Island", Zone::Battlefield);
    let weak = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let equal = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    combat(&mut game, &[attacker]);
    reject(&mut game, block(weak, attacker));
    let mut changed = game.clone();
    put(&mut changed, P, "Island", Zone::Battlefield);
    reject(&mut changed, block(equal, attacker));
    changed.add_counter(equal, CounterKind::PlusOne, 1);
    branch(&mut changed, block(equal, attacker));
    branch(&mut game, block(equal, attacker));
    act(&mut game, Action::FinishBlockers);
    put(&mut game, P, "Island", Zone::Battlefield);
    assert_eq!(game.state.blocks.as_slice(), &[(equal, attacker)]);
}

const ALL: CardRules = CardRules {
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HEXPROOF)
                    .when(StatValue::Not(&StatValue::SourceAttackingOrBlocking)),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlockedByEachDefenderOrNone],
        },
    ],
    ..BODY
};

#[test]
fn optional_whole_defense_counts_tapped_creatures_and_reserves_remaining_pairs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ALL)]);
    for n in [8, 40, 171] {
        let mut game = scenario(P);
        let all = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
        let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let defenders: Vec<_> = (0..n)
            .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        assert!(game.keywords(all).contains(Keywords::HEXPROOF));
        combat(&mut game, &[all, other]);
        assert!(!game.keywords(all).contains(Keywords::HEXPROOF));
        assert!(game.legal_actions().contains(&Action::FinishBlockers));
        let mut unable = game.clone();
        unable.state.objects[defenders[n - 1] as usize].tapped = true;
        reject(&mut unable, block(defenders[0], all));
        act(&mut unable, Action::FinishBlockers);
        let mut committed = game.clone();
        act(&mut committed, block(defenders[1], other));
        reject(&mut committed, block(defenders[0], all));
        Game::take_block_pair_checks();
        assert!(game.legal_actions().contains(&block(defenders[0], all)));
        assert!(Game::take_block_pair_checks() <= n + 128);
        branch(&mut game, block(defenders[0], all));
        reject(&mut game, Action::FinishBlockers);
        reject(&mut game, block(defenders[1], other));
        let mut restart = game.clone();
        act(&mut restart, Action::CancelBlockDeclaration);
        assert!(restart.legal_actions().contains(&Action::FinishBlockers));
        for &id in &defenders[1..] {
            act(&mut game, block(id, all));
        }
        branch(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocks.len(), n);
    }
}

#[test]
fn active_blocker_keeps_blocking_after_its_attacker_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ALL)]);
    let mut game = scenario(P);
    let blocker = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    combat(&mut game, &[attacker]);
    act(&mut game, block(blocker, attacker));
    assert!(game.keywords(blocker).contains(Keywords::HEXPROOF));
    act(&mut game, Action::FinishBlockers);
    assert!(!game.keywords(blocker).contains(Keywords::HEXPROOF));
    game.remove_from_combat(attacker, game.object_ref(attacker));
    assert!(!game.keywords(blocker).contains(Keywords::HEXPROOF));
    game.remove_from_combat(blocker, game.object_ref(blocker));
    assert!(game.keywords(blocker).contains(Keywords::HEXPROOF));
}

const LURE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedAttackerMustBeBlockedByAll],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attached_lures_score_each_able_pair_even_on_an_opposing_bearer() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &LURE), (Card::GrizzlyBears, &ALL)]);
    let mut game = scenario(P);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let [left, right] = [(); 2].map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield));
    for target in [first, first, second] {
        let id = spawn(&mut game, Q, aura, Zone::Battlefield);
        game.state.objects[id as usize].attached_to = Some(game.object_ref(target));
    }
    combat(&mut game, &[first, second]);
    reject(&mut game, Action::FinishBlockers);
    reject(&mut game, block(left, second));
    branch(&mut game, block(left, first));
    reject(&mut game, Action::FinishBlockers);
    branch(&mut game, block(right, first));
    act(&mut game, Action::FinishBlockers);
}
