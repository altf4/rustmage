use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    optional_two_player_exchange(audit);
    combat_target_after_exact_source_departure(audit);
}

fn optional_two_player_exchange(audit: &mut Audit) {
    const AXIS: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Player {
                    opponent_only: false,
                },
                min: 2,
                max: 2,
            }),
            program: &[
                Instruction::MayExchangeTargetPlayersLifeTotals { group: 0, skip: 1 },
                Instruction::ExchangeTargetPlayersLifeTotals(0),
            ],
        }],
        ..CardRules::EMPTY
    };
    for accept in [true, false] {
        let mut t = Deal::new(&["Grizzly Bears", "Shock"])
            .rules("Grizzly Bears", &AXIS)
            .start(audit);
        t.resolve("Grizzly Bears");
        t.cast("Shock", Some(Target::Player(P1)));
        t.pass();
        t.until(K::Targets);
        let choice = |player| Action::ChooseTarget {
            target: Target::Player(player),
        };
        t.act(choice(P1));
        t.reject(choice(P1));
        t.act(choice(P0));
        if t.game().legal_actions().contains(&Action::FinishTargets) {
            t.act(Action::FinishTargets);
        }
        t.pass();
        assert_eq!(t.game().actor(), Some(P0));
        t.act(Action::ChooseOptional { accept });
        assert_eq!(
            t.game().state.players[P0.index()].life,
            if accept { 18 } else { 20 }
        );
        assert_eq!(
            t.game().state.players[P1.index()].life,
            if accept { 20 } else { 18 }
        );
    }
}

fn combat_target_after_exact_source_departure(audit: &mut Audit) {
    const ARMS: CardRules = CardRules {
        keywords: Keywords::VIGILANCE,
        activated: &[ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 1,
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::CombatOpponentOfSource,
            })),
            program: &[Instruction::DamageScaled(AmountValue::SourceToughness)],
            cycling: false,
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
        }],
        ..opener(2, 3)
    };
    const BLOCKER: CardRules = opener(2, 6);
    let source = "Hill Giant";
    let blocker = "Colossal Dreadmaw";
    let mut t = Deal::new(&[source, "Murder"])
        .other(&[blocker])
        .rules(source, &ARMS)
        .rules(blocker, &BLOCKER)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    t.act(Action::Attack { card: t.id(source) });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    t.act(Action::Block {
        attacker: t.id(source),
        blocker: t.id(blocker),
    });
    t.act(Action::FinishBlockers);
    t.mana();
    t.announce_ability(source, 0);
    t.target_card(blocker);
    t.finish_payment();
    t.cast("Murder", Some(t.target(source)));
    t.pass();
    assert_eq!(t.game().object_view(t.id(source)).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(t.id(blocker)).damage, 0);
    t.pass();
    assert_eq!(t.game().object_view(t.id(blocker)).damage, 3);
}
