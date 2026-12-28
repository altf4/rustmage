use super::*;

const HUATLI: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: usize::MAX,
        }),
        sorcery: true,
        ..ability(&[
            Instruction::SourceCounterCost {
                kind: CounterKind::Loyalty,
            },
            Instruction::DamageDivided {
                total: AmountValue::ChosenX,
                remember_creatures: true,
            },
            Instruction::PreventDamagedCreaturesBlockingThisTurn,
        ])
    }],
    ..CardRules::EMPTY
};

const ADMIRAL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ControllerCombatDamagedByThreePirates,
        })),
        program: &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    }],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    divide_paid_loyalty(audit);
    public_three_pirate_history_feeds_a_later_target(audit);
}

fn divide_paid_loyalty(audit: &mut Audit) {
    let mut trial = Deal::new(&["Sorin, Vampire Lord", "Hill Giant", "Bear Cub"])
        .rules("Sorin, Vampire Lord", &HUATLI)
        .start(audit);
    for name in ["Hill Giant", "Bear Cub", "Sorin, Vampire Lord"] {
        trial.resolve(name);
    }
    trial.announce_ability("Sorin, Vampire Lord", 0);
    assert_eq!(trial.kind(), K::SourceCounterAmount);
    trial.act(Action::ChooseSourceCounterAmount { amount: 3 });
    trial.target_card("Bear Cub");
    trial.target_card("Hill Giant");
    trial.act(Action::FinishTargets);
    assert_eq!(trial.kind(), K::TargetAmount);
    trial.reject(Action::AllocateTargetAmount { amount: 0 });
    trial.act(Action::AllocateTargetAmount { amount: 1 });
    trial.act(Action::AllocateTargetAmount { amount: 2 });
    if trial.kind() == K::PayCosts {
        trial.pay();
    }
    trial.pass();
    assert_eq!(
        trial
            .game()
            .object_view(trial.id("Sorin, Vampire Lord"))
            .zone,
        Zone::Graveyard,
    );
    assert_eq!(trial.game().object_view(trial.id("Bear Cub")).damage, 1);
    assert_eq!(trial.game().object_view(trial.id("Hill Giant")).damage, 2);
}

fn public_three_pirate_history_feeds_a_later_target(audit: &mut Audit) {
    let pirates = [
        "Goblin Trailblazer",
        "Fathom Fleet Boarder",
        "Kitesail Corsair",
    ];
    let mut trial = Deal::new(&[pirates[0], pirates[1], pirates[2], "Brazen Freebooter"])
        .other(&["Ornithopter"])
        .rules("Brazen Freebooter", &ADMIRAL)
        .start(audit);
    trial.resolve(pirates[0]);
    trial.resolve(pirates[1]);
    trial.pass(); // Fathom Fleet Boarder's intervening entry trigger uses the stack.
    trial.resolve(pirates[2]);
    trial.main_phase(2);
    trial.resolve("Ornithopter");
    trial.main_phase(3);
    trial.mana();
    trial.resolve("Brazen Freebooter");

    trial.until(K::Attackers);
    for pirate in pirates {
        trial.act(Action::Attack {
            card: trial.id(pirate),
        });
    }
    trial.act(Action::FinishAttackers);
    trial.until(K::Targets);
    assert_eq!(trial.game().state.step, Step::End);
    for viewer in [P0, P1] {
        assert_eq!(
            trial
                .game()
                .observe(viewer)
                .players_combat_damaged_by_three_pirates,
            Some([false, true]),
        );
    }
    trial.reject(Action::ChooseTarget {
        target: trial.target(pirates[0]),
    });
    trial.target_card("Ornithopter");
    if trial
        .game()
        .legal_actions()
        .contains(&Action::FinishTargets)
    {
        trial.act(Action::FinishTargets);
    }
    trial.pass();
    assert_eq!(
        trial.game().object_view(trial.id("Ornithopter")).controller,
        P0
    );

    trial.main_phase(4);
    assert_eq!(
        trial
            .game()
            .observe(P0)
            .players_combat_damaged_by_three_pirates,
        None
    );
}
