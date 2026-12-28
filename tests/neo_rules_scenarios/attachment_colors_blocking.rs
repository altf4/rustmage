use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ADD: AttachedCharacteristics = AttachedCharacteristics {
    name: None,
    form: PermanentForm::AddCreatureSubtypesAndColors,
    creature_types: &["Demon"],
    colors: &[ChoiceColor::Black],
    base: Some((5, 5)),
};
const SET: AttachedCharacteristics = AttachedCharacteristics {
    name: None,
    form: PermanentForm::PreserveWithColors,
    creature_types: &[],
    colors: &[ChoiceColor::Blue],
    base: None,
};
const fn aura(groups: &'static [StaticAbilityGroup]) -> CardRules {
    CardRules {
        effect: Effect::Aura(one(TargetRule::Creature)),
        aura: Some(AuraSpec {
            kinds: 1,
            relation: 0,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            },
        }),
        static_groups: groups,
        ..CardRules::EMPTY
    }
}
const ADD_AURA: CardRules = aura(&[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Type,
    fragments: &[StaticAbilityFragment::AttachedCharacteristics(&ADD)],
}]);
const SET_AURA: CardRules = aura(&[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Type,
    fragments: &[StaticAbilityFragment::AttachedCharacteristics(&SET)],
}]);

#[test]
fn attached_subtypes_share_the_recipients_animation_history() {
    let name = "Mightstone's Animation";
    let _rules = fixture_rules::activate(&[(Card::from_name(name).unwrap(), &ADD_AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let n = 32;
    for _ in 0..n {
        let aura = put(&mut g, p, name, Zone::Battlefield);
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(host));
        g.retimestamp_live_static_source(g.object_ref(aura));
        g.change_object_form(
            g.object_ref(host),
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((2, 2)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            characteristic_layers::AnimationTypeMode::AddCreature,
        );
    }
    Game::take_type_reads();
    let events = ability_evaluation::during_visit(&g, || {
        characteristic_layers::subtype_changes(&g, host, true)
    });
    let reads = Game::take_type_reads();
    assert_eq!(events.len(), n);
    assert!(g.has_subtype(host, "Demon"));
    assert!(
        reads <= 10 * n,
        "{reads} reads for {n} auras and {n} animations"
    );
}
#[test]
fn attachment_adds_color_and_subtype_with_its_own_timestamp_and_sets_base_before_counters() {
    let _rules = fixture_rules::activate(&[
        (
            Card::from_name("Mightstone's Animation").unwrap(),
            &ADD_AURA,
        ),
        (Card::from_name("Stasis Field").unwrap(), &SET_AURA),
    ]);
    for add_first in [true, false] {
        let player = Player::P0;
        let mut g = scenario(player);
        let creature = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        g.add_counter(creature, CounterKind::PlusOne, 1);
        let added = put(&mut g, player, "Mightstone's Animation", Zone::Hand);
        let setter = put(&mut g, player, "Stasis Field", Zone::Hand);
        let (first, second) = if add_first {
            (added, setter)
        } else {
            (setter, added)
        };
        cast(&mut g, first, Some(Target::Card(creature)));
        settle(&mut g);
        let color = |c: ChoiceColor| 1u8 << c.index();
        if add_first {
            assert_eq!(
                g.object_view(creature).colors,
                color(ChoiceColor::Red) | color(ChoiceColor::Black)
            );
            assert!(g.object_view(creature).has_subtype("Demon"));
            assert!(g.object_view(creature).has_subtype("Giant"));
            assert_eq!(stats(&g, creature), (6, 6));
        }
        cast(&mut g, second, Some(Target::Card(creature)));
        settle(&mut g);
        assert_eq!(
            g.object_view(creature).colors,
            color(ChoiceColor::Blue)
                | if add_first {
                    0
                } else {
                    color(ChoiceColor::Black)
                }
        );
        g.move_object(setter, Zone::Hand);
        assert_eq!(
            g.object_view(creature).colors,
            color(ChoiceColor::Red) | color(ChoiceColor::Black)
        );
        g.move_object(added, Zone::Hand);
        assert_eq!(g.object_view(creature).colors, color(ChoiceColor::Red));
        assert!(!g.object_view(creature).has_subtype("Demon"));
        assert_eq!(stats(&g, creature), (4, 4));
    }
}

const RESTRICT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: one(TargetRule::creature_you_control()),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
            },
        ],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
#[test]
fn resolved_block_rule_survives_ability_loss_and_uses_actual_flying_or_reach_on_blockers() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RESTRICT)]);
    let player = Player::P1;
    let mut g = scenario(player);
    let caster = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let ground = put(&mut g, player.other(), "Hill Giant", Zone::Battlefield);
    let reach = put(&mut g, player.other(), "Skyraker Giant", Zone::Battlefield);
    let flying = put(&mut g, player.other(), "Trygon Predator", Zone::Battlefield);
    act(
        &mut g,
        Action::Activate {
            card: caster,
            ability: 0,
            target: Some(Target::Card(target)),
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    let mut fizzled = g.clone();
    fizzled.move_object(target, Zone::Hand);
    settle(&mut fizzled);
    assert!(
        !fizzled
            .keywords(caster)
            .contains(Keywords::ONLY_FLYING_OR_REACH_BLOCKERS)
    );
    settle(&mut g);
    let source = g.object_ref(caster);
    g.remove_abilities_exact(&[source], source, player, AnimationDuration::Permanent);
    for id in [caster, target] {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(
        !expired
            .keywords(caster)
            .contains(Keywords::ONLY_FLYING_OR_REACH_BLOCKERS)
    );
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [caster, target] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for attacker in [caster, target] {
        reject(
            &mut g,
            Action::Block {
                blocker: ground,
                attacker,
            },
        );
    }
    act(
        &mut g,
        Action::Block {
            blocker: reach,
            attacker: caster,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker: flying,
            attacker: target,
        },
    );
}
