// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfNontokenEnters,
            &[Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 2,
            }],
        ),
        TriggeredAbility::dies(&[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Name("Gruff Triplets")],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::DeathEventPower,
                remember: false,
            },
        }]),
    ],
    ..CardRules::EMPTY
};
