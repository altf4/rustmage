use super::*;

const CREATURE: CardRules = opener(2, 2);
const COMPEL: CardRules = spell(&[Instruction::SacrificeOrLoseLife {
    players: PlayerSet::Opponent,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 1 | 64,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
    life: 5,
}]);

#[test]
fn akh_compulsory_sacrifice_forks_without_an_optional_decline() {
    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Opt"])
        .other(&["Grizzly Bears"])
        .rules("Opt", &COMPEL)
        .rules("Grizzly Bears", &CREATURE)
        .start(&mut audit);
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::EffectChoice);
    assert_eq!(trial.game().actor(), Some(P1));
    let choice = trial.game().observe(P0).effect_choice.unwrap();
    assert!(!choice.optional);
    assert_eq!(choice.candidates.len(), 1);
    trial.reject(Action::DeclineEffectPayment);
    let object = choice.candidates[0];
    trial.act(Action::Sacrifice { object });
    assert_eq!(trial.game().object_view(object.card).zone, Zone::Graveyard);
    assert_eq!(trial.game().observe(P0).players[P1.index()].life, 20);
    drop(trial);
    audit.check(&[K::EffectChoice]);
}
