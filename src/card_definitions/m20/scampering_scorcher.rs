pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tokens(Card::from_catalogue_id(10915), 2),
        Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[TargetPredicate::Subtype("Elemental")],
            effect: BattlefieldGroupEffect::Grant(Keywords::HASTE),
        },
    ])],
    ..CardRules::EMPTY
};
