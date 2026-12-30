//! Attachment capacity, pair-specific restrictions and live blocking rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const PATH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO,
        one(TargetRule::CREATURE),
        &[Instruction::TargetsCannotBlockSourceThisTurn],
    )],
    ..CardRules::EMPTY
};
const EXTRA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedAdditionalBlocks(1)],
    }],
    ..CardRules::EMPTY
};
const LIMIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitBlocksByGreaterToughnessThisTurn],
    ),
    ..CardRules::EMPTY
};

fn blocks(g: &mut Game, attackers: &[CardId]) {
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
fn attached_extra_block_and_pair_ban_follow_exact_incarnations() {
    let card = Card::from_name("Hill Giant").unwrap();
    let aura = Card::from_name("Knight's Pledge").unwrap();
    let _scope = fixture_rules::activate(&[(card, &PATH), (aura, &EXTRA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let [first, second, third] = [(); 3].map(|_| spawn(&mut g, p, card, Zone::Battlefield));
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let attachment = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, attachment, Some(Target::Card(blocker)));
    settle(&mut g);
    let activate = Action::Activate {
        card: first,
        ability: 0,
        target: Some(Target::Card(blocker)),
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    act(&mut g, activate);
    settle(&mut g);
    let mut blink = g.clone();
    blink.move_object(blocker, Zone::Exile);
    blink.move_object(blocker, Zone::Battlefield);
    settle(&mut blink);
    let block = |attacker| Action::Block { attacker, blocker };
    blocks(&mut blink, &[first, second]);
    act(&mut blink, block(first));
    reject(&mut blink, block(second));

    blocks(&mut g, &[first, second, third]);
    reject(&mut g, block(first));
    let before = g.snapshot();
    let mut child = g.clone();
    let idx = g
        .legal_actions()
        .iter()
        .position(|a| *a == block(second))
        .unwrap();
    child.apply_index(p.other(), g.revision(), idx).unwrap();
    act(&mut g, block(second));
    assert_eq!(g.snapshot(), child.snapshot());
    act(&mut g, block(third));
    act(
        &mut g,
        Action::Block {
            attacker: first,
            blocker: other,
        },
    );
    act(&mut g, Action::FinishBlockers);
    child.restore(&before).unwrap();
    reject(&mut child, block(first));
    act(&mut child, block(third));
    act(&mut child, block(second));
}

#[test]
fn block_prohibition_reads_live_toughness_including_late_entrants() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &LIMIT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let changed = put(&mut g, p.other(), "Ornithopter", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let late = put(&mut g, p.other(), "Ornithopter", Zone::Battlefield);
    let equal = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let buff = put(&mut g, p, "Brute Strength", Zone::Hand);
    cast(&mut g, buff, Some(Target::Card(changed)));
    settle(&mut g);
    assert_eq!(stats(&g, changed), (3, 3));
    blocks(&mut g, &[attacker]);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: late,
        },
    );
    for blocker in [changed, equal] {
        act(&mut g, Action::Block { attacker, blocker });
    }
    act(&mut g, Action::FinishBlockers);
    g.finish_cleanup();
    assert!(
        g.state
            .combat_rules
            .as_ref()
            .is_none_or(|rules| !rules.greater_toughness_cannot_block_this_turn)
    );
}

#[test]
fn selected_target_receives_separate_damage_from_counter_bearing_creatures() {
    const BATCH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::SelectGroup(1),
                Instruction::AffectBattlefieldGroup {
                    group: BattlefieldGroup::YOUR_CREATURES,
                    predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                    effect: BattlefieldGroupEffect::DealPowerDamageToTarget,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Divination, &BATCH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let new = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let old = put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    g.add_counter(old, CounterKind::PlusOne, 1);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Ancient Brontodon", Zone::Battlefield);
    g.add_counter(victim, CounterKind::PlusOne, 1);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    announce(&mut g, spell, &[Target::Card(new), Target::Card(victim)]);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stats(&stale, new), (3, 3));
    assert_eq!(stale.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(new).damage, 0);
    assert_eq!(stats(&g, new), (3, 3));
    assert_eq!(g.object_view(victim).damage, 5);
    assert_eq!(g.state.players[p.index()].life, 22);
}

#[test]
fn live_attacking_predicate_excludes_idle_creatures() {
    const CHECK: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::Attacking,
                    skip: 1,
                },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Shock").unwrap();
    let _scope = fixture_rules::activate(&[(card, &CHECK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let [attacker, idle] = [(); 2].map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    for target in [idle, attacker] {
        let spell = spawn(&mut g, p, card, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        settle(&mut g);
    }
    assert_eq!(stats(&g, idle), (2, 2));
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn animated_land_gains_a_repeatable_switch_only_for_its_own_incarnation() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[
            ActivatedAbility::untargeted(
                ActivationCost::ZERO,
                &[Instruction::AnimateSourceColoredWithAbility {
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                        base: Some((1, 4)),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: 0b01010,
                    kind: SelfGrantedAbilityKind::Activated { ability: 1 },
                }],
            ),
            ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::ZERO),
                &[Instruction::SwitchPowerToughnessUntilEndOfTurn(
                    Subject::Source,
                )],
            ),
        ],
        extras: &rustmage_core::cards::authored::CardExtras {
            self_granted_activation_templates: &[1],
            ..rustmage_core::cards::authored::CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Restless Spire").unwrap();
    let _rules = fixture_rules::activate(&[(card, &LAND)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = spawn(&mut g, p, card, Zone::Battlefield);
    let origin = g.object_ref(land);
    let granted = |g: &Game| {
        g.legal_actions()
            .into_iter()
            .filter(
                |a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if *source==origin),
            )
            .collect::<Vec<_>>()
    };
    let animate = Action::Activate {
        card: land,
        ability: 0,
        target: None,
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    assert!(granted(&g).is_empty());
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: land,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(&mut g, animate.clone());
    settle(&mut g);
    g.add_counter(land, CounterKind::PlusOne, 1);
    assert_eq!(stats(&g, land), (2, 5));
    let [switch] = granted(&g)
        .try_into()
        .unwrap_or_else(|v: Vec<Action>| panic!("grants {v:?}"));
    let flip = |g: &mut Game| {
        crate::iko::branch(g, switch.clone());
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(g);
        }
    };
    flip(&mut g);
    let mut blink = g.clone();
    blink.move_object(land, Zone::Exile);
    blink.move_object(land, Zone::Battlefield);
    settle(&mut blink);
    assert!(granted(&blink).is_empty());
    assert!(!blink.is_creature(land));
    settle(&mut g);
    assert_eq!(stats(&g, land), (5, 2));
    act(&mut g, animate);
    settle(&mut g);
    assert_eq!(granted(&g).len(), 2);
    assert_eq!(stats(&g, land), (5, 2));
    flip(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, land), (2, 5));
    g.finish_cleanup();
    assert!(!g.is_creature(land));
    assert!(granted(&g).is_empty());
    reject(&mut g, switch);
}
