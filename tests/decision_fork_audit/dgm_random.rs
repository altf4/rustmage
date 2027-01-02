//! A reconstructed game consumes the same sample and shows the same binding.
use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::TAP,
            TargetPlan::Random(TargetRule::Any),
            &[Instruction::damage(1)],
        )],
        ..opener(2, 3)
    };
    let mut t = Deal::new(&["Grizzly Bears"])
        .rules("Grizzly Bears", &SOURCE)
        .start(audit);
    let seed = t.game().state.rng;
    t.announce_ability("Grizzly Bears", 0);
    assert_ne!(t.game().state.rng, seed);
    t.follow_public_sample();
    if t.kind() == K::PayCosts {
        t.pay();
    }
    assert_eq!(t.kind(), K::Priority);
    let targets = &t.game().state.stack[0].targets;
    assert_eq!(targets.len(), 1);
    for p in [P0, P1] {
        assert_eq!(&t.game().observe(p).stack[0].targets, targets);
    }
    t.pass();
}
