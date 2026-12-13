//! Cost-object power and the turn-bound prohibition on blocking by a subtype.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FIRE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfBeheld {
                beheld: true,
                skip: 2,
            },
            Instruction::DamageScaled(AmountValue::ChosenCostCreaturePower),
            Instruction::Skip(1),
            Instruction::Damage(3),
        ],
    ),
    extras: &CardExtras {
        behold_cast: Some(BeholdCastSpec {
            subtype: "Dragon",
            decline_generic: 0,
            grants_flash: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const KICK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::CannotBeBlockedBySubtype {
                subject: Subject::Targets,
                subtype: "Wall",
            },
        ],
    ),
    ..CardRules::EMPTY
};
const STRIP: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RemoveAbilities {
            subject: Subject::Targets,
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};
const TOOLS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureUnblockableWithPowerAtMost(3)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn owned_choice(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let mut branch = g.clone();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    branch
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&saved).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}

fn announce_fire(g: &mut Game, spell: CardId, victim: CardId, chose: bool) {
    act(g, Action::AnnounceCast { card: spell });
    act(g, Action::ChooseCastBehold { pay: chose });
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(g);
    if chose {
        let costs = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap();
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Behold("Dragon"))
            .unwrap() as u16;
        act(g, Action::ChooseCastCost { clause });
    }
}

#[test]
fn paid_dragon_power_tracks_current_or_last_power_for_both_the_spell_and_its_copy() {
    let fork = Card::from_name("Giant Growth").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &FIRE), (fork, &COPY)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let dragon = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.add_counter(victim, CounterKind::PlusOne, 25);
        let original = put(&mut g, p, "Shock", Zone::Hand);
        let copier = put(&mut g, p, "Giant Growth", Zone::Hand);
        let mut decline = g.clone();
        announce_fire(&mut decline, original, victim, false);
        settle(&mut decline);
        assert_eq!(decline.object_view(victim).damage, 3);
        announce_fire(&mut g, original, victim, true);
        let invalid = g.object_ref(other);
        reject(&mut g, Action::ChooseBeholdCost { object: invalid });
        let chosen = g.object_ref(dragon);
        owned_choice(&mut g, Action::ChooseBeholdCost { object: chosen });
        cast(&mut g, copier, Some(Target::Spell(original)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert!(g.state.stack.last().unwrap().is_copy);
        let mut phased = g.clone();
        let slip = put(&mut phased, p, "Slip Out the Back", Zone::Hand);
        cast(&mut phased, slip, Some(Target::Card(dragon)));
        act(&mut phased, Action::Pass);
        owned_choice(&mut phased, Action::Pass);
        assert_eq!(phased.object_ref(dragon), chosen);
        assert_eq!(phased.object_view(dragon).zone, Zone::PhasedOut);
        settle(&mut phased);
        assert_eq!(phased.object_view(victim).damage, 12);
        g.add_counter(dragon, CounterKind::PlusOne, 1);
        let mut departed = g.clone();
        departed.move_object(dragon, Zone::Hand);
        departed.move_object(dragon, Zone::Battlefield);
        assert_ne!(chosen, departed.object_ref(dragon));
        settle(&mut departed);
        assert_eq!(departed.object_view(victim).damage, 12);
        g.add_counter(dragon, CounterKind::PlusOne, 2);
        settle(&mut g);
        assert_eq!(g.object_view(victim).damage, 16);
    }
}

#[test]
fn revealed_dragon_is_public_and_a_kindred_card_with_no_power_deals_zero() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &FIRE)]);
    for (card, damage) in [("Shivan Dragon", 5), ("Crib Swap", 0)] {
        let p = Player::P1;
        let mut g = scenario(p);
        let dragon = put(&mut g, p, card, Zone::Hand);
        let invalid = put(&mut g, p, "Hill Giant", Zone::Hand);
        let victim = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        announce_fire(&mut g, spell, victim, true);
        let object = g.object_ref(dragon);
        let absent = g.object_ref(invalid);
        reject(&mut g, Action::ChooseBeholdCost { object: absent });
        assert!(!g.observe(p.other()).objects.iter().any(|v| v.id == dragon));
        owned_choice(&mut g, Action::ChooseBeholdCost { object });
        assert!(g.observe(p.other()).known_hand.contains(&object));
        g.move_object(dragon, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(victim).damage, damage);
    }
}

fn attack(g: &mut Game, attackers: &[CardId]) {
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
fn wall_prohibition_is_a_turn_rule_for_one_attacker_and_checks_live_blocker_types() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &KICK), (opt, &STRIP)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let wall = put(&mut g, p.other(), "Gibbering Barricade", Zone::Battlefield);
        let changeling = put(&mut g, p.other(), "Changeling Wayfinder", Zone::Battlefield);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(attacker)));
        settle(&mut g);
        let row = BlockerSubtypeProhibitionView {
            attacker: g.object_ref(attacker),
            subtype: "Wall",
        };
        for viewer in [p, p.other()] {
            assert_eq!(g.observe(viewer).blocker_subtype_prohibitions, [row]);
        }
        assert!(g.keywords(attacker).contains(Keywords::HASTE));
        assert_eq!(g.stats(attacker).power, 4);
        let mut cleanup = g.clone();
        cleanup.state.step = Step::Cleanup;
        cleanup.finish_cleanup();
        assert!(cleanup.observe(p).blocker_subtype_prohibitions.is_empty());
        let mut blink = g.clone();
        blink.move_object(attacker, Zone::Hand);
        blink.move_object(attacker, Zone::Battlefield);
        assert!(
            blink
                .observe(p.other())
                .blocker_subtype_prohibitions
                .is_empty()
        );
        let strip = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, strip, Some(Target::Card(attacker)));
        settle(&mut g);
        assert!(!g.keywords(attacker).contains(Keywords::HASTE));
        attack(&mut g, &[attacker, other]);
        reject(
            &mut g,
            Action::Block {
                blocker: wall,
                attacker,
            },
        );
        reject(
            &mut g,
            Action::Block {
                blocker: changeling,
                attacker,
            },
        );
        owned_choice(
            &mut g,
            Action::Block {
                blocker: wall,
                attacker: other,
            },
        );
        act(
            &mut g,
            Action::Block {
                blocker: bear,
                attacker,
            },
        );
        act(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn live_equipment_prohibits_blocks_while_the_wearers_power_is_at_most_three() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &TOOLS)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let equipment = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: equipment,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.object_view(equipment).attached_to,
            Some(g.object_ref(attacker))
        );
        g.state.objects[equipment as usize].tapped = true;
        let block = Action::Block { blocker, attacker };
        let mut four = g.clone();
        four.add_counter(attacker, CounterKind::PlusOne, 1);
        attack(&mut four, &[attacker, other]);
        owned_choice(&mut four, block.clone());
        act(&mut four, Action::FinishBlockers);
        four.set_counters(attacker, Counters::default());
        assert!(four.state.blocks.contains(&(blocker, attacker)));

        let mut detached = g.clone();
        detached.move_object(equipment, Zone::Hand);
        detached.move_object(equipment, Zone::Battlefield);
        attack(&mut detached, &[attacker]);
        owned_choice(&mut detached, block.clone());
        let mut stripped = g.clone();
        let tool = stripped.object_ref(equipment);
        stripped.remove_abilities_exact(&[tool], tool, p, AnimationDuration::EndOfTurn);
        attack(&mut stripped, &[attacker]);
        owned_choice(&mut stripped, block.clone());
        let wearer = g.object_ref(attacker);
        g.remove_abilities_exact(&[wearer], wearer, p, AnimationDuration::EndOfTurn);
        attack(&mut g, &[attacker, other]);
        reject(&mut g, block);
        owned_choice(
            &mut g,
            Action::Block {
                blocker,
                attacker: other,
            },
        );
    }
}
