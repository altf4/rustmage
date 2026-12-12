use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const FACTORY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter {
                    kinds: 1,
                    other: false,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyOfExileCost {
            exceptions: CopyExceptions {
                base: Some((0, 0)),
                artifact: true,
                add_construct_subtype: true,
                construct_bonuses: 1,
                ..CopyExceptions::NONE
            },
            temporary_keywords: Keywords::HASTE,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn copied_cost_card_retains_its_types_and_scaling_while_only_the_original_token_gains_haste() {
    let p = Player::P1;
    let artifact = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &FACTORY)]);
    let mut g = scenario(p);
    let source = spawn(&mut g, p, artifact, Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.step = Step::End;
    reject(&mut g, announce.clone());
    g.state.step = Step::Main1;
    act(&mut g, announce);
    let illegal = g.object_ref(other);
    reject(&mut g, Action::ChooseAdditionalCost { object: illegal });
    let paid = g.object_ref(creature);
    act(&mut g, Action::ChooseAdditionalCost { object: paid });
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    g.move_object(source, Zone::Graveyard);
    g.move_object(creature, Zone::Hand);
    settle(&mut g);
    let tokens = |g: &Game| {
        g.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, o)| {
                (o.zone == Zone::Battlefield && o.is_token()).then_some(id as CardId)
            })
            .collect::<Vec<_>>()
    };
    let first = tokens(&g)[0];
    let first_view = g.object_view(first);
    assert!(first_view.keywords.contains(Keywords::HASTE));
    assert!(first_view.has_subtype("Construct") && first_view.has_subtype("Bear"));
    assert_eq!(first_view.kinds & 17, 17);
    assert_eq!((first_view.power, first_view.toughness), (1, 1));
    {
        let mut branch = g.clone();
        let mimic = put(
            &mut branch,
            p,
            "Taskmaster, Mercenary Mimic",
            Zone::Battlefield,
        );
        branch.begin_step(Step::Main1);
        branch.prepare_triggers();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        settle(&mut branch);
        let copy = branch.object_view(mimic);
        assert!(
            copy.has_subtype("Human")
                && copy.has_subtype("Mercenary")
                && copy.has_subtype("Villain")
        );
        assert!(!copy.has_subtype("Bear") && !copy.has_subtype("Construct"));
        assert_eq!((copy.power, copy.toughness), (1, 1));
        assert_eq!(stats(&branch, first), (1, 1));
    }
    let recipe = g.copiable_recipe(g.object_ref(first));
    g.stage_copy_creation(p, recipe, 1);
    let second = tokens(&g)[1];
    assert_eq!(
        g.stats(first),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        g.stats(second),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert!(!g.object_view(second).keywords.contains(Keywords::HASTE));
    assert!(g.object_search_filter_matches(SearchFilter::NoAbilities, creature));
    assert!(!g.object_search_filter_matches(SearchFilter::NoAbilities, second));
    g.finish_cleanup();
    for token in [first, second] {
        assert!(!g.keywords(token).contains(Keywords::HASTE));
        assert!(g.object_has_rules_abilities(token));
        assert!(!g.object_search_filter_matches(SearchFilter::NoAbilities, token));
    }
    let mut blanked = g.clone();
    blanked.state.step = Step::Main1;
    blanked.state.active = p;
    blanked.state.priority = p;
    blanked.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    let aura = put(&mut blanked, p, "Witness Protection", Zone::Hand);
    cast(&mut blanked, aura, Some(Target::Card(second)));
    settle(&mut blanked);
    assert!(blanked.object_search_filter_matches(SearchFilter::NoAbilities, second));
    assert!(!blanked.object_search_filter_matches(SearchFilter::NoAbilities, first));
    g.move_object(first, Zone::Exile);
    assert_eq!(
        g.stats(second),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}
