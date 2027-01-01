pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackRequiresDefenderLandType(
            BasicLandType::Island,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesMonstrous,
        targets: one(TargetRule::LAND),
        program: &[Instruction::AddBasicLandType {
            subject: Subject::Targets,
            kind: BasicLandType::Island,
        }],
    }],
    ..CardRules::EMPTY
};
