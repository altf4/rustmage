pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::UntapDuringOtherUntapSteps],
    }],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 1],
            }),
            one(TargetRule::CREATURE),
            &[Instruction::PreventTargetAttackAndBlockThisTurn],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 2],
            }),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
