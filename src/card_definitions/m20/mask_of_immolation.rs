pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card::from_catalogue_id(10915),
    }])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: false,
        }],
    }],
    activated: &[
        ActivatedAbility::equip(generic(2)),
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        ),
    ],
    ..CardRules::EMPTY
};
