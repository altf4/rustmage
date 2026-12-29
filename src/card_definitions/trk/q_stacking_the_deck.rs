// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ShuffleYourLibrary,
        Instruction::ExileUntilNonlandGrantCopyCast { ability: 0 },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileFromHand,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::CopyExiledSourceOfferPaidCast],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
