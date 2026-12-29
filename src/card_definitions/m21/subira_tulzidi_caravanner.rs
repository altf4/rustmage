pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::HASTE,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(generic(1)),
            one(TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            &[Instruction::cannot_be_blocked(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::DiscardHand,
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerPowerAtMost(2),
                ability: 0,
                once: false,
            }],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
