//! Later untargeted choices from a triggering spell and cause-specific discard triggers.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Permanent {
                        kinds: 0,
                        relation: CastRelation::You,
                        other: true,
                    },
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyOneOtherControlledCastTarget],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDiscardedByOpponentEffect,
            targets: one(object(0)),
            program: &[Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
const MULTIPLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: object(0),
            min: 4,
            max: 4,
        }),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SingleTargetStackObject),
        &[Instruction::ChangeSingleStackTarget],
    ),
    ..CardRules::EMPTY
};
fn count_tokens(g: &Game, card: &str, owner: Player) -> usize {
    g.observe(owner)
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.is_token()
                && o.controller == owner
                && o.card == Card::from_name(card).unwrap()
        })
        .count()
}
fn reach(g: &mut Game, action: Action) {
    for _ in 0..16 {
        if g.legal_actions().contains(&action) {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority, "missing {action:?}");
        act(g, Action::Pass);
    }
    panic!("missing {action:?}");
}
fn pick(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}

#[test]
fn a_cast_can_offer_multiple_other_controlled_permanents_with_one_untargeted_copy_choice() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &OBSERVER),
        (Card::from_name("Divination").unwrap(), &MULTIPLE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let hill = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(
        &mut g,
        spell,
        &[
            Target::Card(source),
            Target::Card(hill),
            Target::Card(forest),
            Target::Card(other),
        ],
    );
    let choose_hill = pick(&g, hill);
    reach(&mut g, choose_hill.clone());
    let choose_forest = pick(&g, forest);
    let choose_source = pick(&g, source);
    let choose_enemy = pick(&g, other);
    reject(&mut g, choose_source);
    reject(&mut g, choose_enemy);
    reject(&mut g, Action::ChooseOptional { accept: false });
    let root = g.snapshot();
    let mut branch = g.clone();
    let index = g
        .legal_actions()
        .iter()
        .position(|a| a == &choose_hill)
        .unwrap();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut g, choose_hill);
    assert_eq!(branch.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(
        (
            count_tokens(&g, "Hill Giant", p),
            count_tokens(&g, "Forest", p)
        ),
        (1, 0)
    );
    branch.restore(&root).unwrap();
    act(&mut branch, choose_forest);
    settle(&mut branch);
    assert_eq!(
        (
            count_tokens(&branch, "Hill Giant", p),
            count_tokens(&branch, "Forest", p)
        ),
        (0, 1)
    );
}

#[test]
fn resolution_uses_retargeted_or_departed_spells_final_group_and_rechecks_live_permanents() {
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::PROTECTION_EVERYTHING,
            }],
        ),
        ..CardRules::EMPTY
    };
    const BLINK: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    const STEAL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::GainControlUntilEndTurn],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &OBSERVER),
        (Card::Shock, &REDIRECT),
        (Card::from_name("Opt").unwrap(), &SHIELD),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
        (Card::from_name("Lightning Strike").unwrap(), &STEAL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let old = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let new = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(old)));
    let redirect = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, redirect, Some(Target::Spell(spell)));
    let replace = Action::SetStackTarget {
        index: 0,
        target: Target::Card(new),
    };
    reach(&mut g, replace.clone());
    act(&mut g, replace);
    act(&mut g, Action::FinishStackTargets);
    for depart_spell in [false, true] {
        let mut branch = g.clone();
        if depart_spell {
            let counter = put(&mut branch, p, "Negate", Zone::Hand);
            cast(&mut branch, counter, Some(Target::Spell(spell)));
        }
        let selected = pick(&branch, new);
        reach(&mut branch, selected.clone());
        let invalid = pick(&branch, old);
        reject(&mut branch, invalid);
        if depart_spell {
            assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
        }
        act(&mut branch, selected);
        settle(&mut branch);
        assert_eq!(count_tokens(&branch, "Hill Giant", p), 1);
        assert_eq!(count_tokens(&branch, "Savannah Lions", p), 0);
    }
    // The exact target still counts when it gains protection from the spell.
    let mut shielded = g.clone();
    let before = shielded.object_ref(new);
    let respond = |branch: &mut Game, name| {
        if branch.actor() == Some(p) {
            act(branch, Action::Pass);
        }
        let response = put(branch, p.other(), name, Zone::Hand);
        cast(branch, response, Some(Target::Card(new)));
    };
    respond(&mut shielded, "Opt");
    let selected = pick(&shielded, new);
    reach(&mut shielded, selected.clone());
    act(&mut shielded, selected);
    settle(&mut shielded);
    assert_eq!(count_tokens(&shielded, "Hill Giant", p), 1);
    assert_eq!(shielded.object_ref(new), before);
    assert_eq!(stats(&shielded, new), (3, 3));
    // A new incarnation in the same physical card slot is no longer a target.
    let mut stolen = g.clone();
    respond(&mut stolen, "Lightning Strike");
    settle(&mut stolen);
    assert_eq!(stolen.object_view(new).controller, p.other());
    assert_eq!(count_tokens(&stolen, "Hill Giant", p), 0);
    let exact = g.object_ref(new);
    respond(&mut g, "Unsummon");
    settle(&mut g);
    assert_ne!(exact, g.object_ref(new));
    assert_eq!(count_tokens(&g, "Hill Giant", p), 0);
}

#[test]
fn a_source_only_or_opponent_only_target_never_creates_the_cast_trigger() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Grizzly Bears").unwrap(), &OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    for target in [own, enemy] {
        let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
    }
    assert_eq!(
        count_tokens(&g, "Grizzly Bears", p) + count_tokens(&g, "Hill Giant", p),
        0
    );
}

#[test]
fn an_opponents_discard_effect_copies_any_target_permanent_but_own_discard_does_not_trigger() {
    const FORCE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::MayDiscardOrLoseLife {
                players: PlayerSet::Opponent,
                amount: 2,
            }],
        ),
        ..CardRules::EMPTY
    };
    const OWN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::Discard(PlayerSet::Controller, 1)],
        ),
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &OBSERVER),
        (Card::from_name("Divination").unwrap(), &FORCE),
        (Card::from_name("Opt").unwrap(), &OWN),
    ]);
    for (foreign, exile) in [(false, false), (true, false), (true, true)] {
        let caster = if foreign { p.other() } else { p };
        let mut g = scenario(caster);
        let target = put(&mut g, p.other(), "Forest", Zone::Battlefield);
        if exile {
            put(&mut g, caster, "Rest in Peace", Zone::Battlefield);
        }
        let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        put(&mut g, p, "Plains", Zone::Hand);
        let spell = put(
            &mut g,
            caster,
            if foreign { "Divination" } else { "Opt" },
            Zone::Hand,
        );
        cast(&mut g, spell, None);
        let discard = Action::Discard { card };
        reach(&mut g, discard.clone());
        act(&mut g, discard);
        if foreign {
            let choice = Action::ChooseTarget {
                target: Target::Card(target),
            };
            reach(&mut g, choice.clone());
            assert_eq!(g.actor(), Some(p));
            act(&mut g, choice);
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if exile { Zone::Exile } else { Zone::Graveyard }
        );
        assert_eq!(count_tokens(&g, "Forest", p), usize::from(foreign));
    }
}

#[test]
fn personally_discarding_as_a_cast_cost_does_not_trigger_the_opponent_cause() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Grizzly Bears").unwrap(), &OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p.other(), "Island", Zone::Battlefield);
    let card = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let spell = put(&mut g, p, "Thrill of Possibility", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let object = g.object_ref(card);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(count_tokens(&g, "Island", p), 0);
}
