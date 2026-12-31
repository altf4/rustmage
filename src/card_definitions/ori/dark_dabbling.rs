// Direct typed behavior from the pinned Oracle and XMage sources.
const SPELL_MASTERY: AmountValue = AmountValue::Stat(StatValue::Count(
    CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND),
));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Regenerate(Subject::Targets),
            Instruction::draw(1),
            Instruction::IfAmountAtLeast {
                value: SPELL_MASTERY,
                minimum: 2,
                skip: 1,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YourCreaturesExceptTargets,
                predicates: &[],
                effect: BattlefieldGroupEffect::Regenerate,
            },
        ],
    ),
    ..CardRules::EMPTY
};
