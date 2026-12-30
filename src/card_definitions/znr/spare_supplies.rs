const DRAW: &[Instruction] = &[Instruction::draw(1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(DRAW)],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        DRAW,
    )],
    ..CardRules::EMPTY
};
