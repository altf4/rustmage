const GRANTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 1),
        StaticAbilityFragment::AttachmentActivation {
            ability: 1,
            tap_attachment: false,
        },
    ],
}];
const EQUIP: ActivatedAbility = ActivatedAbility::equip(generic(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GRANTS,
    extras: &CardExtras {
        attachment_activation_sacrifice_costs: &[1],
        ..CardExtras::EMPTY
    },
    activated: &[
        EQUIP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
            sorcery: false,
            ..EQUIP
        },
    ],
    ..CardRules::EMPTY
};
