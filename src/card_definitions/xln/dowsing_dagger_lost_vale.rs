pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 1)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card(17204),
                amount: AmountValue::Fixed(2),
                tapped: false,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::may(1), Instruction::TransformSource],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
