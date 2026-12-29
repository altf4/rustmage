pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(3)),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: false,
        }],
    }],

    ..CardRules::EMPTY
};
