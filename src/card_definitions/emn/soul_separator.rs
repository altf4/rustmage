pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::CaptureGraveyardCreatureCopyAndSizedToken {
                exceptions: CopyExceptions {
                    base: Some((1, 1)),
                    add_spirit_subtype: true,
                    add_keywords: Keywords::FLYING,
                    ..CopyExceptions::NONE
                },
                sized_token: Card::from_catalogue_id(18020),
            },
            Instruction::EXILE,
            Instruction::CreateRememberedCopyAtIndex(0),
            Instruction::CreateRememberedCopyAtIndex(1),
        ],
    )],
    ..CardRules::EMPTY
};
