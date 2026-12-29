// Direct rules from pinned Oracle and XMage; gated pending integration.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            nonland: true,
            max_mana: 3,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardLegendary,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
