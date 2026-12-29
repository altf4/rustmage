pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card::from_catalogue_id(7240),
    }])],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentActivation {
                ability: 1,
                tap_attachment: false,
            }],
        },
    ],
    activated: &[
        ActivatedAbility::equip(generic(2)),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            &[Instruction::DESTROY],
        ),
    ],
    extras: &CardExtras {
        attachment_activation_sacrifice_costs: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
