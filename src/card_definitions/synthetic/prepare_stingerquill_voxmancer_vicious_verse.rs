// Vicious Verse prepared by Stingerquill Voxmancer.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::OPPONENT), &[Instruction::damage(1)]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::RED],
        prepared_identity: Some("@prepare/stingerquill_voxmancer_vicious_verse"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
