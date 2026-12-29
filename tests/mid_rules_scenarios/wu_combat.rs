use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

#[test]
fn token_creation_on_target_death_uses_original_incarnation_and_spell_controller() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[Instruction::CreateTokenWhenTargetDiesThisTurn(
                Card::DrakeToken,
            )],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &SPELL)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    let target = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(target)));
    settle(&mut g);
    let mut blink = g.clone();
    blink.move_object(target, Zone::Hand);
    blink.move_object(target, Zone::Battlefield);
    blink.move_object(target, Zone::Graveyard);
    assert!(blink.state.pending_triggers.is_empty());
    let snap = g.snapshot();
    g.move_object(target, Zone::Graveyard);
    assert_eq!(g.state.pending_triggers.len(), 1);
    g.prepare_triggers();
    settle(&mut g);
    assert!(g.state.objects.iter().any(|o| o.card == Card::DrakeToken
        && o.zone == Zone::Battlefield
        && o.controller == p
        && o.is_token()));
    g.restore(&snap).unwrap();
    g.move_object(target, Zone::Exile);
    assert!(g.state.pending_triggers.is_empty());
}

#[test]
fn attachment_evasion_and_prevention_are_rules_of_the_attachment() {
    const EQUIPMENT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::PreventAttachedCombatDamage,
                StaticAbilityFragment::AttachedCannotBeBlockedByPowerAtLeast(4),
            ],
        }],
        ..CardRules::EMPTY
    };
    let gear = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(gear, &EQUIPMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, gear, Zone::Battlefield);
    let bearer = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(source), g.object_ref(bearer)));
    assert!(g.can_block_pair(blocker, bearer));
    g.add_counter(blocker, CounterKind::PlusOne, 1);
    assert!(!g.can_block_pair(blocker, bearer));
    let exact = g.object_ref(bearer);
    g.remove_abilities_exact(&[exact], exact, p, AnimationDuration::Permanent);
    assert!(!g.can_block_pair(blocker, bearer));
    let mut event = DamageEvent {
        source: g.damage_source(bearer),
        target: Target::Player(p.other()),
        amount: 2,
        combat: true,
        preventable: true,
    };
    let starting = g.state.players[p.other().index()].life;
    g.apply_damage_batch(&[event]);
    assert_eq!(g.state.players[p.other().index()].life, starting);
    event.combat = false;
    g.apply_damage_batch(&[event]);
    assert_eq!(g.state.players[p.other().index()].life, starting - 2);
    event.combat = true;
    event.preventable = false;
    g.apply_damage_batch(&[event]);
    assert_eq!(g.state.players[p.other().index()].life, starting - 4);
    g.move_object(source, Zone::Hand);
    assert!(g.can_block_pair(blocker, bearer));
}

#[test]
fn distinct_attackers_are_counted_per_player_after_leaving_or_blinking() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let declare = |g: &mut Game, actor: Player, id: CardId| {
        g.record_declared_attack_history(
            actor,
            &[AttackDeclaration {
                card: id,
                defender: Some(CombatDefender::Player(actor.other())),
                blocked: false,
            }],
        );
    };
    declare(&mut g, p, a);
    declare(&mut g, p, a);
    declare(&mut g, p.other(), b);
    assert_eq!(g.distinct_declared_attackers(p, None), 1);
    g.move_object(a, Zone::Hand);
    assert_eq!(g.distinct_declared_attackers(p, None), 1);
    g.move_object(a, Zone::Battlefield);
    declare(&mut g, p, a);
    assert_eq!(
        g.stat_value(
            StatValue::DistinctOwnDeclaredAttackersThisTurn,
            g.object_ref(a),
            p
        ),
        2
    );
    assert_eq!(g.distinct_declared_attackers(p.other(), None), 1);
}

#[test]
fn private_top_reveal_transforms_only_if_a_qualifying_card_is_actually_revealed() {
    use rustmage_core::cards::authored::CardExtras;
    const FRONT: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        extras: &CardExtras {
            transforming_double_face: true,
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LookAtLibraryTops(PlayerSet::Controller),
                Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
                Instruction::RevealTopTransformSourceIf(LibrarySelectionFilter::Kinds(4 | 8)),
            ],
        }],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let front = Card::GrizzlyBears;
    let back = Card::from_name("Goblin Piker").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT)]);
    rules.pair_faces(front, back);
    for (card, matches) in [("Forest", false), ("Opt", true)] {
        let mut g = scenario(p);
        let id = spawn(&mut g, p, front, Zone::Battlefield);
        let top = put(&mut g, p, card, Zone::Library);
        g.begin_step(Step::Upkeep);
        g.prepare_triggers();
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(
            g.observe(p).known_library_top[p.index()].unwrap().object,
            g.object_ref(top)
        );
        assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(id).card, front);
        assert!(decline.observe(p.other()).last_library_reveal.is_none());
        act(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert!(g.observe(p.other()).last_library_reveal.is_some());
        assert_eq!(g.object_view(id).card, if matches { back } else { front });
        assert_eq!(g.object_view(top).zone, Zone::Library);
    }
}

#[test]
fn attachment_prevention_handles_both_damage_directions_and_unpreventable_events() {
    const FROM: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PreventDamageByAttached],
        }],
        ..CardRules::EMPTY
    };
    const TO: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PreventDamageToAttached],
        }],
        ..FROM
    };
    let gear = Card::from_name("Goldvein Pick").unwrap();
    let p = Player::P0;
    for (rules, outgoing) in [(&FROM, true), (&TO, false)] {
        let _rules = fixture_rules::activate(&[(gear, rules)]);
        let mut g = scenario(p);
        let source = spawn(&mut g, p, gear, Zone::Battlefield);
        let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(source), g.object_ref(bearer)));
        let (dealer, target) = if outgoing {
            (bearer, other)
        } else {
            (other, bearer)
        };
        let mut hit = DamageEvent {
            source: g.damage_source(dealer),
            target: Target::Card(target),
            amount: 1,
            combat: false,
            preventable: true,
        };
        g.apply_damage_batch(&[hit, hit]);
        assert_eq!(g.object_view(target).damage, 0);
        hit.combat = true;
        g.apply_damage_batch(&[hit]);
        assert_eq!(g.object_view(target).damage, 0);
        hit.preventable = false;
        g.apply_damage_batch(&[hit]);
        assert_eq!(g.object_view(target).damage, 1);
        hit.preventable = true;
        g.move_object(source, Zone::Graveyard);
        g.apply_damage_batch(&[hit]);
        assert_eq!(g.object_view(target).damage, 2);
    }
}
