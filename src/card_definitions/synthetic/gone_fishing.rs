// The instant Adventure on Lake-town Mariners, using the established batch blink.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::your_permanent(3),
            min: 2,
            max: 2,
        }),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2439)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
