use super::*;

const KILL: CardRules = on_creature(&[Instruction::Destroy]);
const BODY: CardRules = opener(3, 3);

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Grizzly Bears", "Porcuparrot", "Opt"])
            .rules("Grizzly Bears", &BODY)
            .rules("Opt", &KILL)
            .start(audit);
        t.pick(|a| matches!(a, Action::AnnounceMutate { .. }));
        t.target_card("Grizzly Bears");
        t.finish_payment();
        t.pass();
        t.act(Action::ChooseMutationPlacement { on_top: false });
        t.cast("Opt", Some(t.target("Grizzly Bears")));
        t.pass();
        t.first(K::MergeOrdering);
    }
    {
        let legend = "Ludevic, Necrogenius";
        let mut t = Deal::new(&[legend, legend])
            .rules(legend, &BODY)
            .begin(audit);
        t.until(K::Legend);
        t.first(K::Legend);
    }
    meld(audit);
}

fn meld(audit: &mut Audit) {
    let vanille = "Vanille, Cheerful l'Cie";
    let fang = "Fang, Fearless l'Cie";
    let mut t = Deal::new(&[vanille, fang, "Opt"])
        .rules("Opt", &KILL)
        .start(audit);
    t.resolve(vanille);
    t.pass();
    t.first(K::EffectChoice);
    let victim = t.target(vanille);
    t.resolve(fang);
    // Their real meld trigger starts at the next precombat main phase.
    t.main_phase(3);
    t.mana();
    t.pass();
    t.pick(|a| matches!(a, Action::PayResolutionMana { .. }));
    t.first(K::EffectChoice);
    t.cast("Opt", Some(victim));
    t.pass();
    t.first(K::MeldOrdering);
}
