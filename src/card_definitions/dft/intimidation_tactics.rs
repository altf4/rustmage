// Complete Oracle/XMage: public positive-kind hand choice; exile has no source link.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::RevealTargetHandChoose {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            exile: true,
        }],
    ),
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};
