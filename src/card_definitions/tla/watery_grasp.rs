// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(5)),
        &[
            Instruction::WaterbendCost(5),
            Instruction::ShuffleAttachedIntoOwnerLibrary,
        ],
    )],
    ..CardRules::EMPTY
};
