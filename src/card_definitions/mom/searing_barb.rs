// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(2),
            Instruction::IfSubject {
                subject: Subject::Targets,
                filter: CreatureFilter {
                    relation: -1,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::CANT_BLOCK,
            },
            Instruction::CreateTokensEnteringWithCounters {
                token: Card::from_catalogue_id(6068),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
