// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subject: DepartureSubject::Other,
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        },
        &[
            Instruction::CaptureEntryResult,
            Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::CapturedEntryResultCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
        ],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
