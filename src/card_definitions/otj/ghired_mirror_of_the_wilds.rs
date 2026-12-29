const NEW_TOKEN_YOU_CONTROL: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Token,
    },
    predicate: &TargetPredicate::EnteredBattlefieldThisTurn,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(NEW_TOKEN_YOU_CONTROL),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledNontokenCreatureActivation(
            0,
        )],
    }],
    ..CardRules::EMPTY
};
