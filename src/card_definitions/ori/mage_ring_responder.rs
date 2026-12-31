pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(7)),
        &[Instruction::Untap(Subject::Source)],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::damage(7)],
    }],
    ..CardRules::EMPTY
};
