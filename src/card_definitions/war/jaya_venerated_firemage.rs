// Direct typed behavior from the pinned Oracle and XMage sources.
const AMPLIFY: ReplacementSpec = ReplacementSpec::OtherControlledColorDamagePlus {
    color: ChoiceColor::Red,
    amount: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::loyalty(-2),
            one(TargetRule::Any),
            &[Instruction::damage(2)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, AMPLIFY)],
    }],
    ..CardRules::EMPTY
};
