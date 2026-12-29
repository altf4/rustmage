// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Tap(Subject::Attached)]),
        TriggeredAbility::dies(&[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 2,
            },
            Instruction::scry(1),
            Instruction::draw(1),
        ]),
    ],
    ..CardRules::EMPTY
};
