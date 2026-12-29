pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::Any),
            &[Instruction::EventObjectDamageTargets(3)],
        ),
        ActivatedAbility::equip(generic(1)),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    extras: &CardExtras {
        attachment_activation_sacrifice_costs: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
