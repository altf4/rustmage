pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentActivation {
                ability: 1,
                tap_attachment: false,
            },
        ],
    }],
    extras: &CardExtras {
        attachment_activation_exile_costs: &[1],
        activation_generic_reductions: &[(1, ActivationGenericReduction::SourcePower)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::equip(generic(1)),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(15)),
                one(TargetRule::OPPONENT),
                &[Instruction::ControlTargetPlayerNextTurn],
            )
        },
    ],
    ..CardRules::EMPTY
};
