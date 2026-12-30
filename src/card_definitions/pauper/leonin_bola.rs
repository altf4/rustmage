pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::equip(generic(1)),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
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
    extras: &CardExtras {
        attachment_activation_unattach_costs: &[1],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
