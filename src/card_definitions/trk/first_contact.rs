// Oracle and official TRK release notes: one permanent from this exact mill;
// the first-spell qualification is frozen when the spell is cast.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
            Instruction::may_recover_milled(MilledFilter::Permanent),
            Instruction::IfFirstSpellCastThisGame { skip: 1 },
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
