//! Live permissions for defending creatures and simultaneous battlefield groups.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EXTRA_BLOCK: StaticAbilityGroup = StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControlledAdditionalBlocks(1)],
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS,
                Keywords::VIGILANCE,
            ))],
        },
        EXTRA_BLOCK,
    ],
    ..CardRules::EMPTY
};

fn declare(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn controlled_extra_blocks_stack_and_follow_live_providers() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let first = spawn(&mut g, p.other(), card, Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let attackers = [(); 4].map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield));
    assert_eq!(g.blocker_capacity(blocker), 2);
    assert_eq!(g.blocker_capacity(attackers[0]), 1);
    assert!(!g.keywords(attackers[0]).contains(Keywords::VIGILANCE));
    let second = spawn(&mut g, p.other(), card, Zone::Battlefield);
    spawn(&mut g, p, card, Zone::Battlefield);
    let duelist = put(&mut g, p.other(), "Trueheart Duelist", Zone::Battlefield);
    let guard = put(&mut g, p.other(), "Palace Guard", Zone::Battlefield);
    assert_eq!(g.blocker_capacity(duelist), 4);
    assert_eq!(g.blocker_capacity(guard), usize::MAX);
    let block = |attacker| Action::Block { blocker, attacker };

    let mut removed = g.clone();
    removed.move_object(first, Zone::Graveyard);
    assert_eq!(removed.blocker_capacity(blocker), 2);
    let object = removed.object_ref(second);
    removed.remove_abilities_exact(&[object], object, p, AnimationDuration::EndOfTurn);
    assert_eq!(removed.blocker_capacity(blocker), 1);
    assert!(!removed.keywords(blocker).contains(Keywords::VIGILANCE));
    declare(&mut removed, &attackers);
    act(&mut removed, block(attackers[0]));
    reject(&mut removed, block(attackers[1]));

    declare(&mut g, &attackers);
    assert!(attackers.iter().all(|&id| !g.object_view(id).tapped));
    act(&mut g, block(attackers[0]));
    reject(&mut g, block(attackers[0]));
    act(&mut g, block(attackers[1]));
    let before = g.snapshot();
    let third = block(attackers[2]);
    let index = g.legal_actions().iter().position(|a| a == &third).unwrap();
    let mut branch = g.clone();
    branch
        .apply_index(p.other(), branch.revision(), index)
        .unwrap();
    act(&mut g, third);
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&before).unwrap();
    assert_eq!(branch.snapshot(), before);
    reject(&mut g, block(attackers[3]));
    assert!(g.observe(p).blocks.is_empty());
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.observe(p).blocks.len(), 3);
    for _ in 0..16 {
        if g.object_view(blocker).zone == Zone::Graveyard {
            break;
        }
        if let Some(range) = g.damage_assignment_range() {
            act(
                &mut g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            act(&mut g, Action::Pass);
        }
    }
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

#[test]
fn controlled_extra_blocks_scan_live_sources_once_per_army() {
    const RULE_ONLY: CardRules = CardRules {
        static_groups: &[EXTRA_BLOCK],
        ..PROVIDER
    };
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &RULE_ONLY)]);
    let p = Player::P0;
    for (sources, width) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut g = scenario(p);
        for _ in 0..sources {
            spawn(&mut g, p.other(), card, Zone::Battlefield);
        }
        let mut blockers = Vec::new();
        for _ in 0..width {
            let card = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            g.state.attackers.push(Attacker {
                card,
                defender: Some(CombatDefender::Player(p.other())),
                blocked: false,
            });
            blockers.push(put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield));
        }
        g.state.step = Step::Blockers;
        g.state.pending = Pending::Blockers;
        Game::take_static_block_rule_rows();
        Game::limit_next_legality_check(200 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &id in &blockers {
                    assert_eq!(g.blocker_capacity(id), 1 + sources);
                }
            })
        })
        .expect("capacity must share one static provider pass");
        assert_eq!(Game::take_static_block_rule_rows(), sources);
        let blocker = blockers[0];
        let [first, second] = [0, 1].map(|index| Action::Block {
            blocker,
            attacker: g.state.attackers[index].card,
        });
        act(&mut g, first);
        Game::take_static_block_rule_rows();
        assert!(g.legal_actions().contains(&second));
        assert_eq!(Game::take_static_block_rule_rows(), sources);
        act(&mut g, second);
    }
}
