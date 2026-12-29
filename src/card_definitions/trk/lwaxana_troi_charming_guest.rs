// Oracle and official Star Trek release notes; pinned XMage class is absent.
const OWN_OTHER_CREATURE: TargetRule = TargetRule::OTHER_CREATURE_YOU_CONTROL;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(OWN_OTHER_CREATURE),
        &[Instruction::DoubleTargetTriggersWhileSourceTapped],
    )],
    ..CardRules::EMPTY
};
