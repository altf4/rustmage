pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::LAND),
            &[Instruction::GrantLandManaChoiceUntilSourceCast {
                colors: colors::WHITE | colors::BLUE | colors::GREEN,
            }],
        )
    }],

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
    }],
    ..CardRules::EMPTY
};
