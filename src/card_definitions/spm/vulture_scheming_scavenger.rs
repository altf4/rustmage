// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Villain"),
                ..BattlefieldFilter::YOURS
            }]),
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Grant(Keywords::FLYING),
        },
    ])],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(5, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
