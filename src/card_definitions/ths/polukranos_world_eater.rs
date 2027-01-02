pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 0,
            },
            Instruction::Monstrosity(AmountValue::ChosenX),
        ],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesMonstrous,
        targets: TargetPlan::up_to(usize::MAX, TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::DamageDivided {
                total: AmountValue::ChosenX,
                remember_creatures: false,
            },
            Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::AbilitySource,
                factor: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
