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

const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::CreaturesAndTheirAttachments,
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn creature_and_attachment_destruction_is_one_event_across_controllers() {
    // A witness dying with an Equipment must still observe that departure.
    const WITNESS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::on_departure(
            DepartureRule {
                kinds: ARTIFACT_KIND,
                ..DepartureRule::DIES
            },
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let sweep = Card::from_name("Day of Judgment").unwrap();
    let _rules = fixture_rules::activate(&[(sweep, &SWEEP), (Card::HillGiant, &WITNESS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let witness = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let survivor = put(&mut g, p.other(), "Darksteel Colossus", Zone::Battlefield);
    let bow = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(bow), g.object_ref(survivor)));
    let pacifism = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, pacifism, Some(Target::Card(survivor)));
    settle(&mut g);
    let spare = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let on_land = put(&mut g, p, "New Horizons", Zone::Battlefield);
    g.state.objects[on_land as usize].attached_to = Some(g.object_ref(land));
    let curse = put(&mut g, p, "Curse of Hospitality", Zone::Battlefield);
    g.state.objects[curse as usize].attached_to_player = Some(p.other());
    let spell = spawn(&mut g, p, sweep, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    let before = g.snapshot();
    let mut indexed = g.clone();
    let pass = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed
        .apply_index(p.other(), indexed.revision(), pass)
        .unwrap();
    act(&mut g, Action::Pass);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().id, witness);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    for id in [witness, victim, bow, pacifism] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    for id in [survivor, spare, land, on_land, curse] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
    }
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn destruction_freezes_live_attachment_grants_and_honors_regeneration() {
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Regenerate(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    const ARMOR: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(
                Keywords::INDESTRUCTIBLE,
            )],
        }],
        ..CardRules::EMPTY
    };
    let sweep = Card::from_name("Day of Judgment").unwrap();
    let armor = Card::from_name("Short Bow").unwrap();
    let _rules =
        fixture_rules::activate(&[(sweep, &SWEEP), (armor, &ARMOR), (Card::Shock, &SHIELD)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let equipment = spawn(&mut g, p, armor, Zone::Battlefield);
    let protected = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(protected)));
    assert!(g.keywords(protected).contains(Keywords::INDESTRUCTIBLE));
    let regenerating = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let rope = put(&mut g, p.other(), "Rope", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(rope), g.object_ref(regenerating)));
    let shield = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, shield, Some(Target::Card(regenerating)));
    settle(&mut g);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let aura = put(&mut g, p, "Crackling Emergence", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(land)));
    settle(&mut g);
    assert!(g.is_creature(land));
    let spell = spawn(&mut g, p, sweep, Zone::Hand);
    cast(&mut g, spell, None);
    let mut detached = g.clone();
    detached.move_object(protected, Zone::Exile);
    detached.move_object(protected, Zone::Battlefield);
    settle(&mut detached);
    assert!(detached.on_battlefield(equipment));
    assert_eq!(detached.object_view(protected).zone, Zone::Graveyard);
    settle(&mut g);
    for id in [protected, regenerating, land] {
        assert!(g.on_battlefield(id));
    }
    for id in [equipment, rope, aura] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(!g.keywords(protected).contains(Keywords::INDESTRUCTIBLE));
    assert!(g.object_view(regenerating).tapped);
    assert!(g.observe(p).regeneration_shields.is_empty());
    assert!(!g.is_creature(land));
}

#[test]
fn creature_and_attachment_group_uses_one_metered_battlefield_walk() {
    let sweep = Card::from_name("Day of Judgment").unwrap();
    let _rules = fixture_rules::activate(&[(sweep, &SWEEP)]);
    let p = Player::P0;
    for width in [40, 171] {
        let mut g = scenario(p);
        let spell = spawn(&mut g, p, sweep, Zone::Hand);
        cast(&mut g, spell, None);
        let mut expected = Vec::new();
        for _ in 0..width {
            let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            let attachment = put(&mut g, p, "Short Bow", Zone::Battlefield);
            g.state.objects[attachment as usize].attached_to = Some(g.object_ref(host));
            expected.extend([host, attachment]);
        }
        Game::limit_next_legality_check(200 * g.state.objects.len());
        let ids = g
            .check_work(|| {
                ability_evaluation::during_visit(&g, || {
                    g.group_recipients(
                        BattlefieldGroup::CreaturesAndTheirAttachments,
                        &g.state.stack[0],
                    )
                })
            })
            .expect("one frozen attachment group");
        assert_eq!(ids, expected);
    }
}
