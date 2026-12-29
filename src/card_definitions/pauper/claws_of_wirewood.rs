pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(3),
                players: GroupDamagePlayers::AfterPermanents(PlayerSet::Each),
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
