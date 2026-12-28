// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 4 },
            Instruction::CaptureSearchResult,
            Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::Subtype("Food"), 1)),
            Instruction::IfSearchPutInHand { skip: 1 },
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: Card(5246),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
