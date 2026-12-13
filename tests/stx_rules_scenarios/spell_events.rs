use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::Book,
            amount: AmountValue::CastOrCopySpellManaValue,
        }],
    }],
    ..CardRules::EMPTY
};
const X_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    exhaust: false,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
    program: &[Instruction::CopyTargetSpell {
        group: 0,
        retarget: false,
        exceptions: CopyExceptions::NONE,
    }],
    once_per_turn: false,
    sorcery: false,
};
const COPIER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[COPY],
    ..CardRules::EMPTY
};

fn resolve(game: &mut Game) {
    for _ in 0..64 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending_triggers.is_empty()
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishStackTargets
            )
        });
    }
    panic!("spell-event fixture failed to settle");
}

#[test]
fn cast_and_each_committed_copy_freeze_x_and_do_not_increment_cast_history_twice() {
    let _fixture =
        fixture_rules::activate(&[(Card::HillGiant, &OBSERVER), (Card::Shock, &X_SPELL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let teach = put(&mut game, player, "Teach by Example", Zone::Hand);
        cast(&mut game, teach, None);
        resolve(&mut game);
        let own = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let other = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let original = put(&mut game, player, "Shock", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: original });
        act(&mut game, Action::ChooseX { value: 3 });
        pay(&mut game);
        let root = game.snapshot();
        let mut child = game.clone();
        resolve(&mut game);
        assert_eq!(game.counter_count(own, CounterKind::Book), 8);
        assert_eq!(game.counter_count(other, CounterKind::Book), 0);
        assert_eq!(
            game.state.players[player.index()].instant_sorcery_cast_this_turn,
            2
        );
        child.restore(&root).unwrap();
        for _ in 0..64 {
            if child.state.stack.is_empty()
                && child.state.resolving.is_none()
                && child.state.pending_triggers.is_empty()
                && child.state.pending == Pending::Priority
            {
                break;
            }
            let index = child
                .legal_actions()
                .iter()
                .position(|action| {
                    matches!(
                        action,
                        Action::Pass | Action::PutTrigger { .. } | Action::FinishStackTargets
                    )
                })
                .unwrap();
            child
                .apply_index(child.actor().unwrap(), child.revision(), index)
                .unwrap();
        }
        assert_eq!(child.snapshot(), game.snapshot());
    }
}

#[test]
fn copying_an_opposing_spell_uses_the_copy_controller_and_ignores_permanent_spells() {
    let copier = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[
        (Card::HillGiant, &OBSERVER),
        (Card::Shock, &X_SPELL),
        (copier, &COPIER),
    ]);
    for spell_name in ["Shock", "Grizzly Bears"] {
        let caster = Player::P0;
        let copy_controller = caster.other();
        let mut game = scenario(caster);
        let original_observer = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let copy_observer = put(&mut game, copy_controller, "Hill Giant", Zone::Battlefield);
        let source = put(&mut game, copy_controller, "Short Bow", Zone::Battlefield);
        let original = put(&mut game, caster, spell_name, Zone::Hand);
        if spell_name == "Shock" {
            act(&mut game, Action::AnnounceCast { card: original });
            act(&mut game, Action::ChooseX { value: 2 });
            pay(&mut game);
        } else {
            cast(&mut game, original, None);
        }
        for _ in 0..8 {
            if game.actor() == Some(copy_controller) {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.actor(), Some(copy_controller));
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(original),
            },
        );
        if game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayCosts { .. }))
        {
            pay(&mut game);
        }
        resolve(&mut game);
        let expected = if spell_name == "Shock" { 3 } else { 0 };
        assert_eq!(
            game.counter_count(original_observer, CounterKind::Book),
            expected
        );
        assert_eq!(
            game.counter_count(copy_observer, CounterKind::Book),
            expected
        );
        assert_eq!(
            game.state.players[copy_controller.index()].spells_cast_this_turn,
            0
        );
        if spell_name == "Grizzly Bears" {
            assert!(
                game.state
                    .objects
                    .iter()
                    .any(|o| o.card == Card::GrizzlyBears
                        && o.zone == Zone::Battlefield
                        && o.controller == copy_controller)
            );
        }
    }
}
