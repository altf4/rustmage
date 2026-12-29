const ACTIVATE: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::HASTE,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::mana(generic(1)),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::cannot_be_blocked(Subject::Targets)],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::DiscardHand,
                    filter: SacrificeFilter::ANY,
                }),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerPowerAtMost(2),
                ability: 0,
                once: false,
            }],
            ..ACTIVATE
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
